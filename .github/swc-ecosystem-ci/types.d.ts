// eslint-disable-next-line n/no-unpublished-import
import type { AGENTS } from "@antfu/ni";

/**
 * Package manager agent name accepted by `@antfu/ni`.
 *
 * `@antfu/ni` 0.23.2 no longer exports its `Agent` type, so derive it from
 * the exported `AGENTS` list instead.
 */
export type Agent = (typeof AGENTS)[number];

export interface EnvironmentData {
  root: string;
  workspace: string;
  swcPath: string;
  cwd: string;
  env: ProcessEnv;
}

export interface RunOptions {
  workspace: string;
  root: string;
  swcPath: string;
  verify?: boolean;
  skipGit?: boolean;
  release?: string;
  agent?: Agent;
  build?: Task | Task[];
  test?: Task | Task[];
  beforeInstall?: Task | Task[];
  beforeBuild?: Task | Task[];
  beforeTest?: Task | Task[];
  /**
   * Passed to fnm
   */
  nodeVerison?: string;
  isWasm?: boolean
}

type Task = string | { script: string; args?: string[] } | (() => Promise<any>);

export interface CommandOptions {
  suites?: string[];
  release: string;
  verify?: boolean;
}

export interface RepoOptions {
  repo: string;
  dir?: string;
  branch?: string;
  tag?: string;
  commit?: string;
  shallow?: boolean;
  overrides?: Overrides;
}

export interface Overrides {
  [key: string]: string | boolean;
}

export interface ProcessEnv {
  [key: string]: string | undefined;
}
