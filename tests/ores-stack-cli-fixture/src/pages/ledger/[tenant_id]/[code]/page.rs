#[ores_page(
    renderer = "mash",
    delivery = "ssr_only",
    render = "dynamic",
    title = "Ledger account balance",
    auth = "session",
    database = "read_only",
    data_sources("rpc:GetAccountBalance"),
    tags("quaestor-ledger-test", "ledger")
)]
pub async fn page() {}
