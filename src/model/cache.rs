//! Responses prompt caching. Never assume a hit when authorizing a paid call.
use super::{CreditEstimate, LONG_INPUT, Model, Pricing, SEARCH_NANODOLLARS};
use crate::Result;
use rusqlite::params;
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
pub enum CacheTtl {
    #[default]
    #[serde(rename = "30m")]
    Minutes30,
    #[serde(rename = "12h")]
    Hours12,
}

impl CacheTtl {
    pub fn label(self) -> &'static str {
        match self {
            Self::Minutes30 => "30m",
            Self::Hours12 => "12h",
        }
    }
    fn write_rate(self, input: i64) -> i64 {
        match self {
            Self::Minutes30 => input * 5 / 4,
            Self::Hours12 => input * 5 / 2,
        }
    }
}

// Explicit mode with no breakpoints skips writes for one-off calls and when
// only ordinary input fits. Reusable conversations use message boundaries.
impl Pricing {
    pub(super) fn caching(mut self, ttl: CacheTtl) -> Self {
        self.cache = Some(ttl);
        self
    }
    pub(super) fn options(&self) -> Value {
        match self.cache {
            Some(ttl) => json!({"mode":"implicit","ttl":ttl.label()}),
            None => json!({"mode":"explicit"}),
        }
    }
    pub(super) fn reserve_cost(&self, input: i64, output: i64) -> i64 {
        let rate = self
            .cache
            .map_or(self.input, |ttl| ttl.write_rate(self.input));
        let nanos = self.cost(input, input * rate, output);
        (nanos + 999) / 1000
    }
    fn cost(&self, input: i64, input_nanos: i64, output: i64) -> i64 {
        if input > LONG_INPUT {
            input_nanos * 2 + output * self.output * 3 / 2
        } else {
            input_nanos + output * self.output
        }
    }
}

#[derive(Default, Debug)]
pub(super) struct Meter {
    pub input: i64,
    pub reads: i64,
    pub writes: i64,
    pub savings: i64,
    pub nanos: i64,
}

fn count(details: &Value, key: &str) -> Option<i64> {
    match details.get(key) {
        None => Some(0),
        Some(v) => v.as_i64().filter(|n| (0..=2_000_000).contains(n)),
    }
}

impl Meter {
    pub(super) fn parse(p: &Pricing, usage: &Value, searches: i64) -> Option<Self> {
        let input = usage["input_tokens"]
            .as_i64()
            .filter(|n| (0..=2_000_000).contains(n))?;
        let output = usage["output_tokens"]
            .as_i64()
            .filter(|n| (0..=200_000).contains(n))?;
        if input + output == 0 {
            return None;
        }
        let details = &usage["input_tokens_details"];
        let reads = count(details, "cached_tokens")?;
        let split = &details["cache_write_tokens_details"];
        let (short, long) = if split.is_object() {
            (
                count(split, "ttl_30m_tokens")?,
                count(split, "ttl_12h_tokens")?,
            )
        } else {
            // Older responses may report only a total. Helper requests one TTL per call.
            if input >= 1024 && p.cache.is_some() && details.get("cache_write_tokens").is_none() {
                return None;
            }
            let total = count(details, "cache_write_tokens")?;
            match p.cache {
                Some(CacheTtl::Hours12) => (0, total),
                _ => (total, 0),
            }
        };
        let writes = short + long;
        if reads + writes > input
            || (details.get("cache_write_tokens").is_some()
                && count(details, "cache_write_tokens")? != writes)
        {
            return None;
        }
        let input_nanos = (input - reads - writes) * p.input
            + reads * p.cached
            + short * CacheTtl::Minutes30.write_rate(p.input)
            + long * CacheTtl::Hours12.write_rate(p.input);
        let actual = p.cost(input, input_nanos, output);
        Some(Self {
            input,
            reads,
            writes,
            savings: p.cost(input, input * p.input, output) - actual,
            nanos: actual + searches * SEARCH_NANODOLLARS,
        })
    }
}

impl Model<'_> {
    // Update the original reservation and the owner's non-content counters
    // atomically. For unknown usage leave the reservation in place.
    pub(super) fn settle_response(
        &self,
        id: i64,
        pricing: &Pricing,
        usage: &Value,
        searches: i64,
    ) -> Result<()> {
        let Some(meter) = Meter::parse(pricing, usage, searches) else {
            self.add_estimate(CreditEstimate {
                nanodollars: searches * SEARCH_NANODOLLARS,
                incomplete: true,
            });
            return Ok(());
        };
        self.add_estimate(CreditEstimate {
            nanodollars: meter.nanos,
            incomplete: false,
        });
        let mut db = self.db.conn()?;
        let tx = db.transaction()?;
        tx.execute(
            "UPDATE usage SET micros=?2 WHERE id=?1",
            params![id, (meter.nanos + 999) / 1000],
        )?;
        tx.execute("INSERT INTO prompt_usage(usage_id,input_tokens,reads,writes,saved_nanos) VALUES(?1,?2,?3,?4,?5)",
            params![id,meter.input,meter.reads,meter.writes,meter.savings])?;
        tx.commit()?;
        Ok(())
    }

    pub fn cache_status(&self, start: i64, end: i64) -> Result<String> {
        let (input, reads, writes, saved): (i64,i64,i64,i64) = self.db.conn()?.query_row(
            "SELECT coalesce(sum(input_tokens),0),coalesce(sum(reads),0),coalesce(sum(writes),0),coalesce(sum(saved_nanos),0)
             FROM prompt_usage p JOIN usage u ON u.id=p.usage_id WHERE u.created>=?1 AND u.created<?2",
             params![start,end],|r| Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?)))?;
        let label = if saved < 0 { "extra cost" } else { "saved" };
        Ok(format!(
            "Prompt cache · {} · this period\n{reads} of {input} input tokens reused ({:.1}%) · {writes} written\nEstimated net {label} · US${:.6}",
            self.cfg.prompt_cache_ttl.label(),
            reads as f64 * 100. / input.max(1) as f64,
            saved.unsigned_abs() as f64 / 1e9
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::rates;

    #[test]
    fn reads_and_both_write_lifetimes_are_priced_once() {
        let p = rates("gpt-6.3-astra").unwrap().caching(CacheTtl::Hours12);
        let mut usage = json!({"input_tokens":5000,"output_tokens":10,"input_tokens_details":{
            "cached_tokens":2000,"cache_write_tokens":2500,
            "cache_write_tokens_details":{"ttl_30m_tokens":1500,"ttl_12h_tokens":1000}
        }});
        let bill = Meter::parse(&p, &usage, 1).unwrap();
        assert_eq!(
            bill.nanos,
            2_000 * 400 + 1_500 * 10000 + 1000 * 20000 + 500 * 8000 + 10 * 40000 + 10_000_000
        );
        assert_eq!(bill.savings, 200_000);
        usage["input_tokens"] = json!(300_000);
        let long = Meter::parse(&p, &usage, 0).unwrap();
        assert_eq!(long.savings, 400_000);
        assert_eq!(long.nanos, 300_000 * 16000 - 400_000 + 600_000);
        assert!(long.nanos <= p.reserve_cost(300_000, 10) * 1000);
        usage["input_tokens_details"] = json!({"cache_write_tokens":300_000,"cached_tokens":0});
        let cold = Meter::parse(&p, &usage, 0).unwrap();
        assert_eq!(cold.nanos, p.reserve_cost(300_000, 10) * 1000);
        assert_eq!(cold.savings, -7_200_000_000);
    }

    #[test]
    fn missing_or_inconsistent_counts_cannot_release_reservations() {
        let p = rates("gpt-6-luna").unwrap().caching(CacheTtl::Minutes30);
        for details in [
            json!({}),
            json!({"cached_tokens":1000,"cache_write_tokens":1001}),
            json!({"cached_tokens":-1,"cache_write_tokens":0}),
            json!({"cached_tokens":1,"cache_write_tokens":2,"cache_write_tokens_details":{"ttl_30m_tokens":10}}),
        ] {
            let usage =
                json!({"input_tokens":2000,"output_tokens":2,"input_tokens_details":details});
            assert!(Meter::parse(&p, &usage, 0).is_none());
        }
        let usage = json!({"input_tokens":2000,"output_tokens":2,"input_tokens_details":{"cache_write_tokens":2000}});
        assert_eq!(Meter::parse(&p, &usage, 0).unwrap().nanos, 251_000);
    }
}
