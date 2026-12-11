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
export interface FoundApp {
  name: string;
  exe: string;
  args: string | null;
  workDir: string | null;
  source: string;
  icon: string | null;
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
  deviceGroup: number | null;
  ecoEnabled: boolean;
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
  eco: boolean;
}
export interface MetricsSnapshot {
  instances: InstanceMetrics[];
  systemCpu: number;
  systemMemUsedMb: number;
  systemMemTotalMb: number;
  systemMemAvailableMb: number;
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
export type Lang = "en" | "vi";
export interface Settings {
  language: Lang;
  launchDelayMs: number;
  minimizeToTray: boolean;
  autostart: boolean;
  sandboxieDir: string | null;
  ecoEnabled: boolean;
  ecoIdleSecs: number;
  ecoTrimOnlyWhenLowRam: boolean;
  ecoLowRamPercent: number;
  ecoMinimize: boolean;
}
export interface InstanceUpdate {
  displayName: string;
  profileId: number | null;
  autoRestart: boolean;
}
export interface DiskUsage {
  instanceId: number;
  bytes: number;
  junkBytes: number;
}
