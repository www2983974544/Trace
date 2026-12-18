export type PeriodType = 'day' | 'week' | 'month' | 'year';

export interface Entry {
  id: number;
  entryDate: string;
  content: string;
  wordCount: number;
  createdAt: number;
  updatedAt: number;
}

export interface EntrySummary {
  id: number;
  entryDate: string;
  preview: string;
  wordCount: number;
  updatedAt: number;
}

export interface AiReport {
  id: number;
  periodType: PeriodType | string;
  periodLabel: string;
  startDate: string;
  endDate: string;
  model: string;
  prompt: string;
  content: string;
  createdAt: number;
}

export interface AppSettings {
  geminiApiKey: string;
  geminiModel: string;
  geminiBaseUrl: string;
  theme: 'system' | 'light' | 'dark' | string;
  privacyBlurEnabled: boolean;
}

export interface LockStatus {
  enabled: boolean;
  hint: string;
}

export interface PeriodRange {
  periodType: PeriodType;
  label: string;
  startDate: string;
  endDate: string;
}

export interface ExportPreview {
  range: PeriodRange;
  entryCount: number;
  charCount: number;
  estimatedTokens: number;
  filename: string;
  content: string;
}

export interface ImportResult {
  importedEntries: number;
  updatedEntries: number;
  skippedEntries: number;
  importedReports: number;
}

export interface GeminiChunkPayload {
  requestId: string;
  delta: string;
}

export interface GeminiTestResult {
  model: string;
  latencyMs: number;
  replyPreview: string;
}

export interface LanServerInfo {
  ip: string;
  port: number;
  address: string;
  addresses: string[];
  pin: string;
  deviceName: string;
  platform: string;
}

export interface LanPeer {
  deviceName: string;
  platform: string;
  ip: string;
  port: number;
  address: string;
}

export interface LanSyncOutcome {
  remoteDeviceName: string;
  localImport: ImportResult;
  remoteImport: ImportResult;
}

export interface LanSyncReceivedEvent {
  remoteDeviceName: string;
  localImport: ImportResult;
}
