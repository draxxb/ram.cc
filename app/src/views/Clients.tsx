import { useEffect, useState } from "react";
import { api, type ClientView } from "../api";
import { ConfirmDialog } from "../dialogs";
import { Btn } from "../components";
import { useApp } from "../store";

export function ClientsView() {
  const { toast, accounts, nameOf } = useApp();
  const [busy, setBusy] = useState<number | null>(null);
  const [retry, confirm] = useState<ClientView | null>(null);
  const [rows, setRows] = useState<ClientView[]>([]);
  useEffect(() => {
    let alive = true;
    const load = async () => {
      try {
        const r = await api.clientsSnapshot();
        if (alive) setRows(r);
      } catch {
        /* ignore */
      }
    };
    void load();
    let timer: number | undefined;
    const pause = () => {
      window.clearInterval(timer);
      timer = undefined;
    };
    const resume = () => {
      pause();
      void load();
      timer = window.setInterval(load, 3000);
    };
    if (document.hasFocus()) timer = window.setInterval(load, 3000);
    window.addEventListener("focus", resume);
    window.addEventListener("blur", pause);
    return () => {
      alive = false;
      pause();
      window.removeEventListener("focus", resume);
      window.removeEventListener("blur", pause);
    };
  }, []);
  const close = async (client: ClientView, skip = false) => {
    setBusy(client.pid);
    try {
      const result = await api.closeClient(client, skip);
      if (result === "retry") confirm(client);
      else
        toast(
          result === "saved"
            ? "Final lives and day saved. Close requested."
            : "Asked the client to close.",
        );
    } catch (e) {
      toast(String(e), "bad");
    } finally {
      setBusy(null);
    }
  };
  return (
    <div className="clients">
      {retry && (
        <ConfirmDialog
          title="Close without a new reading?"
          text="The final counter could not be confirmed. The client is still open and its last saved reading is unchanged. Cancel to try again."
          onClose={() => confirm(null)}
          onYes={() => close(retry, true)}
        />
      )}
      {rows.some((c) => c.can_scan) && (
        <p className="muted">
          Save &amp; close briefly brings Rogue Lineage to the front to confirm
          lives and day before closing.
        </p>
      )}
      {rows.length === 0 ? (
        <div className="empty">
          <div>
            <b>No Roblox clients running.</b>
            <br />
            Launch an account from Accounts; its client appears here once
            Windows shows it.
          </div>
        </div>
      ) : (
        <>
          <div className="row" style={{ marginBottom: 10, gap: 8 }}>
            <Btn
              sm
              onClick={async () => {
                try {
                  toast(
                    `Minimized ${await api.clientsMinimizeAll(true)} client(s).`,
                  );
                } catch (e) {
                  toast(String(e), "bad");
                }
              }}
            >
              Minimize all
            </Btn>
            <Btn
              sm
              onClick={async () => {
                try {
                  toast(
                    `Restored ${await api.clientsMinimizeAll(false)} client(s).`,
                  );
                } catch (e) {
                  toast(String(e), "bad");
                }
              }}
            >
              Restore all
            </Btn>
            <span className="hint">
              Minimizing never steals focus. Main and Full quality accounts are
              included here; the automatic limits skip them.
            </span>
          </div>
          <table className="table">
            <thead>
              <tr>
                <th>Account</th>
                <th>PID</th>
                <th style={{ textAlign: "right" }}>Working set</th>
                <th style={{ textAlign: "right" }}>Private</th>
                <th></th>
              </tr>
            </thead>
            <tbody>
              {rows.map((c) => (
                <tr key={c.pid}>
                  <td>
                    {c.account != null ? (
                      nameOf(
                        accounts.find((a) => a.id === c.account)?.username ??
                          c.account_name ??
                          "",
                      )
                    ) : (
                      <span className="muted">Unassigned</span>
                    )}
                  </td>
                  <td className="mono muted">{c.pid}</td>
                  <td style={{ textAlign: "right" }}>{c.working_set_mb} MB</td>
                  <td style={{ textAlign: "right" }}>{c.private_mb} MB</td>
                  <td style={{ textAlign: "right" }}>
                    <Btn sm disabled={busy !== null} onClick={() => close(c)}>
                      {busy === c.pid
                        ? "Checking…"
                        : c.can_scan
                          ? "Save & close"
                          : "Close"}
                    </Btn>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </>
      )}
    </div>
  );
}
