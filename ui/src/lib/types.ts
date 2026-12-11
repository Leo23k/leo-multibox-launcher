export interface App {
  id: number;
  name: string;
  exePath: string;
  args: string;
  workDir: string | null;
  iconPath: string | null;
  category: string;
  createdAt: number;
}
export interface NewApp {
  name: string;
  exePath: string;
  args?: string;
  workDir?: string;
  category?: string;
}
export interface Profile {
  id: number;
  name: string;
  color: string;
  notes: string | null;
  createdAt: number;
}
export interface NewProfile {
  name: string;
  color?: string;
  notes?: string;
}
export type BoxPreset = "game" | "game_no_net" | "app";
export interface Instance {
  id: number;
  appId: number;
  profileId: number | null;
  boxName: string;
  displayName: string;
  preset: BoxPreset;
  autoRestart: boolean;
  createdAt: number;
}
export interface NewInstance {
  appId: number;
  profileId?: number;
  displayName?: string;
  preset?: BoxPreset;
}
export interface InstanceStatus {
  instanceId: number;
  running: boolean;
  pids: number[];
}
export interface SandboxStatus {
  installed: boolean;
  installDir: string | null;
  version: string | null;
  serviceRunning: boolean;
  driverRunning: boolean;
}
export interface InstanceMetrics {
  instanceId: number;
  running: boolean;
  pids: number[];
  cpu: number;
  memMb: number;
}
export interface MetricsSnapshot {
  instances: InstanceMetrics[];
  systemCpu: number;
  systemMemUsedMb: number;
  systemMemTotalMb: number;
  launcherMemMb: number;
}
export interface WindowInfo {
  hwnd: number;
  instanceId: number;
  pid: number;
  title: string;
  x: number;
  y: number;
  width: number;
  height: number;
  minimized: boolean;
}
export type ArrangeMode = "grid" | "columns" | "cascade";
export interface Settings {
  launchDelayMs: number;
  minimizeToTray: boolean;
  autostart: boolean;
  sandboxieDir: string | null;
}
export interface InstanceUpdate {
  displayName: string;
  profileId: number | null;
  autoRestart: boolean;
}
