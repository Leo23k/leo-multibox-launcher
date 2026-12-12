import { invoke } from "@tauri-apps/api/core";
import type {
  App, NewApp, Profile, NewProfile, Instance, NewInstance, InstanceStatus, SandboxStatus,
  InstanceUpdate, FoundApp, WindowInfo, ArrangeMode, Settings, DiskUsage,
} from "./types";

export const ipc = {
  sandboxStatus: () => invoke<SandboxStatus>("sandbox_status"),
  bundledSandboxie: () => invoke<string | null>("bundled_sandboxie"),
  installSandboxie: () => invoke<SandboxStatus>("install_sandboxie"),
  listApps: () => invoke<App[]>("list_apps"),
  addApp: (input: NewApp) => invoke<App>("add_app", { input }),
  scanApps: () => invoke<FoundApp[]>("scan_apps"),
  resolveAppPath: (path: string) => invoke<FoundApp>("resolve_app_path", { path }),
  removeApp: (id: number) => invoke<void>("remove_app", { id }),
  listProfiles: () => invoke<Profile[]>("list_profiles"),
  addProfile: (input: NewProfile) => invoke<Profile>("add_profile", { input }),
  removeProfile: (id: number) => invoke<void>("remove_profile", { id }),
  listInstances: () => invoke<Instance[]>("list_instances"),
  createInstance: (input: NewInstance) => invoke<Instance>("create_instance", { input }),
  removeInstance: (id: number) => invoke<void>("remove_instance", { id }),
  launchInstance: (id: number) => invoke<void>("launch_instance", { id }),
  updateBaseGame: (id: number) => invoke<void>("update_base_game", { id }),
  stopInstance: (id: number) => invoke<void>("stop_instance", { id }),
  launchAll: () => invoke<string[]>("launch_all"),
  stopAll: () => invoke<void>("stop_all"),
  updateApp: (v: { id: number; input: NewApp }) => invoke<App>("update_app", v),
  updateInstance: (v: { id: number; input: InstanceUpdate }) => invoke<Instance>("update_instance", v),
  cloneInstance: (v: { id: number; displayName: string | null }) => invoke<Instance>("clone_instance", v),
  setInstanceEco: (v: { id: number; enabled: boolean }) => invoke<Instance>("set_instance_eco", v),
  instanceDiskUsage: () => invoke<DiskUsage[]>("instance_disk_usage"),
  cleanInstance: (v: { id: number }) => invoke<number>("clean_instance", v),
  listWindows: () => invoke<WindowInfo[]>("list_windows"),
  arrangeWindows: (v: { mode: ArrangeMode; instanceIds: number[] | null }) => invoke<number>("arrange_windows", v),
  focusInstance: (id: number) => invoke<void>("focus_instance", { id }),
  tagWindowTitles: () => invoke<number>("tag_window_titles"),
  saveLayout: () => invoke<number>("save_layout"),
  restoreLayout: () => invoke<number>("restore_layout"),
  setLowPriority: (v: { id: number; enabled: boolean }) => invoke<void>("set_low_priority", v),
  getSettings: () => invoke<Settings>("get_settings"),
  updateSettings: (input: Settings) => invoke<Settings>("update_settings", { input }),
  openLogDir: () => invoke<void>("open_log_dir"),
  instanceStatuses: () => invoke<InstanceStatus[]>("instance_statuses"),
};

export function errMsg(e: unknown): string {
  return typeof e === "string" ? e : e instanceof Error ? e.message : String(e);
}
