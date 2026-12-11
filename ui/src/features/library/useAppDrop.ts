import { useEffect, useRef, useState } from "react";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { useQueryClient } from "@tanstack/react-query";
import { ipc, errMsg } from "../../lib/ipc";
import { toast } from "../../lib/toast";
import { tr } from "../../i18n";
import type { App, FoundApp } from "../../lib/types";

const OK_EXT = /\.(exe|lnk|url)$/i;

/** Listens for file drops on the window. Returns whether a drag is hovering. */
export function useAppDrop(apps: App[], onSingle: (f: FoundApp) => void) {
  const qc = useQueryClient();
  const [over, setOver] = useState(false);
  const latest = useRef({ apps, onSingle });
  latest.current = { apps, onSingle };

  useEffect(() => {
    let un: (() => void) | undefined;
    let dead = false;
    const handleDrop = async (paths: string[]) => {
      const good = paths.filter((p) => OK_EXT.test(p));
      if (good.length < paths.length) toast.info(tr("drop.unsupported"));
      const found: FoundApp[] = [];
      for (const p of good) {
        try { found.push(await ipc.resolveAppPath(p)); } catch (e) { toast.error(errMsg(e)); }
      }
      if (found.length === 0) return;
      if (found.length === 1) { latest.current.onSingle(found[0]); return; }
      const have = new Set(latest.current.apps.map((a) => a.exePath.toLowerCase()));
      let ok = 0;
      for (const f of found) {
        if (have.has(f.exe.toLowerCase())) continue;
        have.add(f.exe.toLowerCase());
        try {
          await ipc.addApp({ name: f.name, exePath: f.exe, args: f.args ?? undefined, workDir: f.workDir ?? undefined });
          ok++;
        } catch (e) { toast.error(errMsg(e)); }
      }
      await qc.invalidateQueries({ queryKey: ["apps"] });
      toast.success(ok > 0 ? tr("find.addedN", { n: ok }) : tr("drop.allExist"));
    };
    getCurrentWebview()
      .onDragDropEvent((e) => {
        const p = e.payload;
        if (p.type === "enter" || p.type === "over") setOver(true);
        else if (p.type === "leave") setOver(false);
        else if (p.type === "drop") { setOver(false); void handleDrop(p.paths); }
      })
      .then((u) => { if (dead) u(); else un = u; })
      .catch(() => { /* not running in Tauri */ });
    return () => { dead = true; un?.(); };
  }, [qc]);

  return over;
}
