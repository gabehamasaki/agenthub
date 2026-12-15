/// Tokens that one model spent in one turn of an agent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TokenSpend {
    pub model: String,
    /// Fresh input, without the cache reads and writes below.
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub cache_read_tokens: u64,
    pub cache_write_tokens: u64,
}
