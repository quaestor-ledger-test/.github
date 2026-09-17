#[ores_page(
    renderer = "mash",
    delivery = "ssr_only",
    render = "dynamic",
    title = "Verify posting",
    data_sources("rpc:VerifyPosting"),
    tags("quaestor-ledger-test", "verify")
)]
pub async fn page() {}
