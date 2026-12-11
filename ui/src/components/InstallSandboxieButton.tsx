import { Download, LoaderCircle } from "lucide-react";
import { ipc } from "../lib/ipc";
import { useAction } from "../lib/hooks";
import { Button } from "./Button";
import { useT } from "../i18n";

/** Installs the Sandboxie-Plus bundled with the launcher. Queries are refreshed by useAction. */
export function InstallSandboxieButton({ version }: { version: string }) {
  const t = useT();
  const install = useAction(ipc.installSandboxie, t("sandboxie.installed"));
  const pending = install.isPending;

  return (
    <div className="mt-3 flex flex-col items-start gap-1.5">
      <Button
        variant="primary"
        disabled={pending}
        onClick={() => install.mutate(undefined)}
        icon={pending ? <LoaderCircle size={15} className="animate-spin" /> : <Download size={15} />}
      >
        {pending ? t("sandboxie.installing") : t("sandboxie.install", { version })}
      </Button>
      <p className="text-xs text-muted">{t("sandboxie.adminNote")}</p>
    </div>
  );
}
