// Shapes of the JSON the Rust API sends and accepts (see src/domain/*.rs). Dates are ISO strings.

export interface CurrentUser {
  id: string;
  name: string;
  username: string;
  /** Has the Keycloak admin role: opens Board settings, creates boards. */
  is_admin: boolean;
}

export interface Column {
  key: string;
  name: string;
  position?: number;
}

export interface Board {
  id: string;
  slug: string;
  name: string;
  channel: string | null;
  columns: Column[];
  created_at: string;
}

/** Who may open a board: everyone signed in, or only the groups and users in `rules`. */
export type BoardVisibility = 'everyone' | 'restricted';

export interface AccessRule {
  /** `group`: a full Keycloak group path (`/design`); `user`: a Keycloak user id. */
  kind: 'group' | 'user';
  value: string;
  /** Shown for user rules (the username). */
  label?: string | null;
}

/** A board with its access settings, as the admin API sends it. */
export interface AdminBoard extends Board {
  access: BoardVisibility;
  rules: AccessRule[];
}

export interface AdminBoardPatch {
  name?: string;
  channel?: string;
  access?: BoardVisibility;
  rules?: AccessRule[];
}

export interface DirectoryGroup {
  path: string;
}

export interface DirectoryUser {
  id: string;
  username: string;
  name: string;
}

export interface NewBoard {
  slug: string;
  name: string;
  channel: string | null;
  columns: Column[];
}

export type Priority = 'low' | 'medium' | 'high' | 'urgent';

export interface Task {
  id: string;
  key: string;
  title: string;
  description: string;
  board: string;
  status: string;
  status_name: string;
  assignee: string | null;
  sprint: string | null;
  priority: Priority;
  labels: string[];
  created_at: string;
  updated_at: string;
}

export interface NewTask {
  board: string;
  title: string;
  description?: string;
  status?: string;
  assignee?: string | null;
  priority?: Priority;
  labels?: string[];
  sprint?: string;
}

/** `assignee: ''` unassigns, `sprint: ''` takes the task out of its sprint. */
export interface TaskPatch {
  status?: string;
  assignee?: string;
  priority?: Priority;
  labels?: string[];
  sprint?: string;
}

export type SprintState = 'planned' | 'active' | 'closed';

export interface Sprint {
  id: string;
  board: string;
  name: string;
  start_date: string;
  end_date: string;
  state: SprintState;
  task_count: number;
  completed_count: number;
  created_at: string;
}

export interface NewSprint {
  name: string;
  start_date: string;
  end_date: string;
}

export interface Channel {
  id: string;
  name: string;
  created_at: string;
}

export interface Message {
  id: string;
  channel_id: string;
  parent_id: string | null;
  author: string;
  author_id: string | null;
  body: string;
  created_at: string;
}

export interface Thread {
  channel: string;
  pinned_at: string;
  root: Message;
  replies: Message[];
}

export interface Criterion {
  id: string;
  text: string;
  done: boolean;
  created_at: string;
}

export interface Comment {
  id: string;
  author: string;
  author_id: string | null;
  body: string;
  created_at: string;
}

export type TranscriptStatus = 'recording' | 'processing' | 'done' | 'summary_failed';

export interface Segment {
  author: string;
  author_id: string;
  started_at: string;
  text: string;
}

export interface Transcript {
  id: string;
  channel: string;
  started_by: string;
  started_at: string;
  ended_at: string | null;
  status: TranscriptStatus;
  summary: string | null;
  segments: Segment[];
}

export interface TaskContext {
  task: Task;
  sprint: Sprint | null;
  threads: Thread[];
  criteria: Criterion[];
  comments: Comment[];
  transcripts: Transcript[];
}

export interface ActiveCall {
  channel: string;
  participants: number;
}

export interface TranscriptionConfig {
  enabled: boolean;
  chunk_seconds: number;
}

export interface CallConfig {
  ice_servers: RTCIceServer[];
  transcription: TranscriptionConfig;
}

export type PresenceStatus = 'online' | 'huddle' | 'focus' | 'away';

export interface PresenceUser {
  id: string;
  name: string;
  status: PresenceStatus;
  text: string;
  since: string;
}
