import { useEffect, useState } from "react";
import { check, type Update } from "@tauri-apps/plugin-updater";
import { relaunch } from "@tauri-apps/plugin-process";
import { Download, X } from "lucide-react";
import { useT } from "../i18n";
import { toast } from "../lib/toast";

const FIRST_CHECK_MS = 5_000;
const CHECK_EVERY_MS = 6 * 60 * 60 * 1000;
const SKIP_KEY = "leo.update.dismissed";

/** Kiểm tra bản mới trên GitHub Releases và cho cập nhật ngay trong app. */
export function UpdateBanner() {
  const t = useT();
  const [update, setUpdate] = useState<Update | null>(null);
  const [progress, setProgress] = useState<number | null>(null);

  useEffect(() => {
    let dead = false;
    const run = async () => {
      try {
        const u = await check();
        if (!dead && u && localStorage.getItem(SKIP_KEY) !== u.version) setUpdate(u);
      } catch {
        // Không có mạng hoặc chưa có bản phát hành: bỏ qua, thử lại lần sau.
      }
    };
    const first = setTimeout(run, FIRST_CHECK_MS);
    const every = setInterval(run, CHECK_EVERY_MS);
    return () => { dead = true; clearTimeout(first); clearInterval(every); };
  }, []);

  if (!update) return null;

  const install = async () => {
    let total = 0;
    let done = 0;
    setProgress(0);
    try {
      await update.downloadAndInstall((e) => {
        if (e.event === "Started") total = e.data.contentLength ?? 0;
        else if (e.event === "Progress") {
          done += e.data.chunkLength;
          if (total > 0) setProgress(Math.round((done / total) * 100));
        } else if (e.event === "Finished") setProgress(100);
      });
      await relaunch();
    } catch (err) {
      setProgress(null);
      toast.error(t("update.failed", { error: String(err) }));
    }
  };

  const later = () => {
    localStorage.setItem(SKIP_KEY, update.version);
    setUpdate(null);
  };

  return (
    <div className="flex items-center gap-3 border-b border-accent/30 bg-accent/10 px-4 py-2 text-sm">
      <Download className="size-4 shrink-0 text-accent" />
      <span className="min-w-0 flex-1 truncate">
        {t("update.available", { version: update.version })}
      </span>
      {progress === null ? (
        <>
          <button
            onClick={install}
            className="rounded-md bg-accent px-3 py-1 text-xs font-semibold text-white hover:brightness-110"
          >
            {t("update.install")}
          </button>
          <button onClick={later} title={t("update.later")} className="rounded p-1 text-muted hover:text-text">
            <X className="size-4" />
          </button>
        </>
      ) : (
        <span className="text-xs text-muted">{t("update.downloading", { percent: progress })}</span>
      )}
    </div>
  );
}
