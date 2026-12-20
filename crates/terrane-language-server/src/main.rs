use tokio::io::{stdin, stdout};
use tower_lsp_server::{LspService, Server};

#[tokio::main]
async fn main() {
    let (service, socket) = LspService::build(terrane_language_server::Backend::new)
        .custom_method(
            "terrane/generatedRust",
            terrane_language_server::Backend::generated_rust,
        )
        .custom_method(
            "terrane/analysisStatus",
            terrane_language_server::Backend::analysis_status,
        )
        .custom_method(
            "terrane/batchQuery",
            terrane_language_server::Backend::batch_query,
        )
        .custom_method(
            "terrane/explainOwnership",
            terrane_language_server::Backend::explain_ownership,
        )
        .custom_method(
            "terrane/changeImpact",
            terrane_language_server::Backend::change_impact,
        )
        .finish();
    Server::new(stdin(), stdout(), socket).serve(service).await;
}
