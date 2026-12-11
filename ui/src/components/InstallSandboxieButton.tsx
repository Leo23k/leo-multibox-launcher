import { Download, LoaderCircle } from "lucide-react";
import { ipc } from "../lib/ipc";
import { useAction } from "../lib/hooks";
import { Button } from "./Button";

/** Cài Sandboxie-Plus từ bản đóng gói kèm launcher. Queries được làm mới bởi useAction. */
export function InstallSandboxieButton({ version }: { version: string }) {
  const install = useAction(ipc.installSandboxie, "Đã cài Sandboxie-Plus");
  const pending = install.isPending;

  return (
    <div className="mt-3 flex flex-col items-start gap-1.5">
      <Button
        variant="primary"
        disabled={pending}
        onClick={() => install.mutate(undefined)}
        icon={pending ? <LoaderCircle size={15} className="animate-spin" /> : <Download size={15} />}
      >
        {pending ? "Đang cài… hãy chấp nhận hộp thoại quyền admin của Windows" : `Cài Sandboxie-Plus ${version}`}
      </Button>
      <p className="text-xs text-muted">Windows sẽ hỏi quyền admin một lần vì Sandboxie-Plus dùng driver.</p>
    </div>
  );
}
