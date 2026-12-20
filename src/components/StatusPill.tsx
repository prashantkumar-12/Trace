export function StatusPill({ status }: { status: string }) {
  const cls =
    status === "Resolved" || status === "Success"
      ? "pill green"
      : status === "Failed"
      ? "pill red"
      : "pill blue";
  return <span className={cls}>{status}</span>;
}
