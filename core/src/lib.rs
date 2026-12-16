pub mod conflictos;
pub mod detail;
pub mod fetch;
pub mod filter;
pub mod git_cmd;
pub mod gitlab;
pub mod graph;
pub mod mesa;
pub mod pistas;
pub mod repo;

/// Versión del núcleo de Vinilo.
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_no_vacia() {
        assert!(!version().is_empty());
    }
}
