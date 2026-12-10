import { Grid2X2 } from "lucide-react";
import { errorMessage, ipc } from "../lib/ipc";

/** Opens the dedicated, centred Linux launcher window instead of drawing a clipped menu inside the dock. */
export function LinuxLauncherButton() {
  const open = () => {
    void ipc.openWindow("launcher").catch((error) => {
      void ipc.pushToast({ title: "Could not open launcher", subtitle: errorMessage(error) });
    });
  };
  return (
    <div className="shrink-0" data-no-drag>
      <button type="button" data-testid="linux-applications-button" className="lb-winbtn lb-focus flex shrink-0 items-center justify-center"
        title="Applications" aria-label="Applications" onClick={open}>
        <Grid2X2 size={20} strokeWidth={1.8}/>
      </button>
    </div>
  );
}
