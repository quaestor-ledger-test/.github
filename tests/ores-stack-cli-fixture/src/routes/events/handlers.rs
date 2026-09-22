#[ores_operation(
    spec = WatchLedgerEventsOperation,
    key = "quaestor_ledger.events.watch_stream",
    codecs("json"),
    default_codec = "json",
    audiences("browser", "server"),
    scope = "regular",
    stream = "server_stream"
)]
pub async fn watch_stream(
    ctx: TypedOperationContext<AppState, WatchLedgerEventsOperation>,
) -> ServerStreamResult<WatchLedgerEventsOperation> {
    todo!()
}
