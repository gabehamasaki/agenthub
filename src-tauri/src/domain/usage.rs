use super::{agent::AgentId, project::ProjectId};

/// What one agent spent on one model, in one project and one local day.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DailySpend {
    /// `YYYY-MM-DD` in the user's time zone.
    pub day: String,
    pub project_id: ProjectId,
    pub project_name: String,
    pub agent_id: AgentId,
    pub agent_name: String,
    pub spend: TokenSpend,
}

/// Tokens that one model spent in one turn of an agent, or the sum of several turns.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TokenSpend {
    pub model: String,
    /// Fresh input, without the cache reads and writes below.
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub cache_read_tokens: u64,
    pub cache_write_tokens: u64,
}

impl TokenSpend {
    /// What the tokens would cost at the provider's API prices, in millionths of a dollar.
    /// `None` for a model without a known price. Plans bill by subscription, so this is
    /// an estimate of the value used, not of a bill.
    pub fn estimated_cost_micros(&self) -> Option<u64> {
        let price = price_of(&self.model)?;
        let micros = u128::from(self.input_tokens) * u128::from(price.input)
            + u128::from(self.output_tokens) * u128::from(price.output)
            + u128::from(self.cache_read_tokens) * u128::from(price.cache_read)
            + u128::from(self.cache_write_tokens) * u128::from(price.cache_write);
        u64::try_from(micros.div_ceil(1_000_000)).ok()
    }
}

/// Millionths of a dollar per million tokens, which is the same as dollars per token.
struct ModelPrice {
    prefix: &'static str,
    input: u64,
    output: u64,
    cache_read: u64,
    cache_write: u64,
}

/// Claude bills a 5-minute cache write at 1.25 times the input.
const fn claude(prefix: &'static str, input: u64, output: u64, cache_read: u64) -> ModelPrice {
    ModelPrice {
        prefix,
        input,
        output,
        cache_read,
        cache_write: input / 4 * 5,
    }
}

/// Gemini reports no cache writes; its hourly cache storage is left out.
const fn gemini(prefix: &'static str, input: u64, output: u64, cache_read: u64) -> ModelPrice {
    ModelPrice {
        prefix,
        input,
        output,
        cache_read,
        cache_write: input,
    }
}

const DOLLAR: u64 = 1_000_000;
const CENT: u64 = DOLLAR / 100;

/// API list prices checked on 2026-12-15, below 200 thousand tokens of context where it matters. A model matches the longest prefix of its id, so
/// `claude-opus-4-5-20251101` and `gemini-4-neon-high` find their base model.
const PRICES: &[ModelPrice] = &[
    claude("claude-fable-5-2", 8 * DOLLAR, 40 * DOLLAR, 20 * CENT),
    claude("claude-mythos-5-2", 8 * DOLLAR, 40 * DOLLAR, 20 * CENT),
    claude("claude-fable-5", 10 * DOLLAR, 50 * DOLLAR, DOLLAR),
    claude("claude-mythos-5", 10 * DOLLAR, 50 * DOLLAR, DOLLAR),
    claude("claude-opus-5-5", 4 * DOLLAR, 20 * DOLLAR, 20 * CENT),
    claude("claude-opus-5", 5 * DOLLAR, 25 * DOLLAR, 50 * CENT),
    claude("claude-opus-4", 15 * DOLLAR, 75 * DOLLAR, 150 * CENT),
    claude("claude-opus-4-5", 5 * DOLLAR, 25 * DOLLAR, 50 * CENT),
    claude("claude-opus-4-6", 5 * DOLLAR, 25 * DOLLAR, 50 * CENT),
    claude("claude-opus-4-7", 5 * DOLLAR, 25 * DOLLAR, 50 * CENT),
    claude("claude-opus-4-8", 5 * DOLLAR, 25 * DOLLAR, 50 * CENT),
    claude("claude-sonnet-5-5", 2 * DOLLAR, 10 * DOLLAR, 10 * CENT),
    claude("claude-sonnet-5", 2 * DOLLAR, 10 * DOLLAR, 20 * CENT),
    claude("claude-sonnet-4", 3 * DOLLAR, 15 * DOLLAR, 30 * CENT),
    claude("claude-haiku-5-5", 10 * CENT, 50 * CENT, CENT),
    claude("claude-haiku-4-5", DOLLAR, 5 * DOLLAR, 10 * CENT),
    gemini("gemini-4-carbon", 4 * DOLLAR, 20 * DOLLAR, 20 * CENT),
    gemini("gemini-4-argon", 4 * DOLLAR, 20 * DOLLAR, 20 * CENT),
    gemini("gemini-4-neon", 3 * DOLLAR, 15 * DOLLAR, 15 * CENT),
    gemini("gemini-4-hydrogen", 150 * CENT, 750 * CENT, 75 * CENT / 10),
    gemini("gemini-3.8-flash", 75 * CENT, 375 * CENT, 75 * CENT / 10),
    gemini("gemini-3.6-flash", 75 * CENT, 375 * CENT, 75 * CENT / 10),
    gemini("gemini-3.5-flash-lite", 30 * CENT, 250 * CENT, 3 * CENT),
    gemini("gemini-3.1-pro", 2 * DOLLAR, 12 * DOLLAR, 20 * CENT),
    gemini(
        "gemini-3.1-flash-lite",
        25 * CENT,
        150 * CENT,
        25 * CENT / 10,
    ),
    gemini("gemini-3-flash", 50 * CENT, 3 * DOLLAR, 5 * CENT),
    gemini("gemini-2.5-pro", 125 * CENT, 10 * DOLLAR, 125 * CENT / 10),
    gemini("gemini-2.5-flash", 30 * CENT, 250 * CENT, 3 * CENT),
    gemini("gemini-2.5-flash-lite", 10 * CENT, 40 * CENT, CENT),
];

fn price_of(model: &str) -> Option<&'static ModelPrice> {
    PRICES
        .iter()
        .filter(|price| model.starts_with(price.prefix))
        .max_by_key(|price| price.prefix.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spend(model: &str, input: u64, output: u64, read: u64, write: u64) -> TokenSpend {
        TokenSpend {
            model: model.into(),
            input_tokens: input,
            output_tokens: output,
            cache_read_tokens: read,
            cache_write_tokens: write,
        }
    }

    #[test]
    fn prices_each_kind_of_token() {
        // $4 + $20 + $0.20 + $5 per million of each.
        let cost = spend(
            "claude-opus-5-5",
            1_000_000,
            1_000_000,
            1_000_000,
            1_000_000,
        )
        .estimated_cost_micros();
        assert_eq!(cost, Some(29_200_000));
    }

    #[test]
    fn a_dated_or_leveled_id_finds_its_base_model() {
        let dated = spend("claude-opus-4-5-20251101", 1_000_000, 0, 0, 0);
        assert_eq!(dated.estimated_cost_micros(), Some(5 * DOLLAR));
        let older = spend("claude-opus-4-1", 1_000_000, 0, 0, 0);
        assert_eq!(older.estimated_cost_micros(), Some(15 * DOLLAR));
        let leveled = spend("gemini-4-neon-high", 0, 1_000_000, 0, 0);
        assert_eq!(leveled.estimated_cost_micros(), Some(15 * DOLLAR));
        let lite = spend("gemini-2.5-flash-lite", 1_000_000, 0, 0, 0);
        assert_eq!(lite.estimated_cost_micros(), Some(10 * CENT));
    }

    #[test]
    fn a_few_tokens_cost_at_least_a_millionth() {
        assert_eq!(
            spend("claude-haiku-5-5", 1, 0, 0, 0).estimated_cost_micros(),
            Some(1)
        );
    }

    #[test]
    fn an_unknown_model_has_no_price() {
        assert_eq!(
            spend("claude-default", 10, 10, 0, 0).estimated_cost_micros(),
            None
        );
    }
}
