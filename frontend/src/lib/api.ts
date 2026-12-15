/**
 * SINGLE typed HTTP + SSE client. Components MUST never call `fetch()`
 * directly — every request goes through this module.
 */

import type {
  AuditRequest,
  AuditResponse,
  AuditStepEvent,
  AuditSummary,
  AuthMeResponse,
  FreeAuditRequest,
  MemberDto,
  Role,
  WorkspaceDto,
} from "../types/api";

const API_BASE: string =
  (import.meta.env["VITE_API_URL"] as string | undefined) ?? "http://localhost:8080";

export class ApiError extends Error {
  readonly code: string;
  readonly status: number;

  constructor(code: string, message: string, status: number) {
    super(message);
    this.name = "ApiError";
    this.code = code;
    this.status = status;
  }
}

interface RequestOptions {
  method?: "GET" | "POST" | "PATCH" | "DELETE";
  body?: unknown;
}

async function request<T>(path: string, options: RequestOptions = {}): Promise<T> {
  const init: RequestInit = {
    method: options.method ?? "GET",
    credentials: "include",
    headers: { accept: "application/json" },
  };
  if (options.body !== undefined) {
    init.headers = { ...init.headers, "content-type": "application/json" };
    init.body = JSON.stringify(options.body);
  }

  const response = await fetch(`${API_BASE}${path}`, init);
  if (!response.ok) {
    let code = "request_failed";
    let message = `Request failed (HTTP ${response.status}).`;
    try {
      const body = (await response.json()) as {
        error?: { code?: string; message?: string };
      };
      code = body.error?.code ?? code;
      message = body.error?.message ?? message;
    } catch {
      // Non-JSON error body: keep the generic message.
    }
    throw new ApiError(code, message, response.status);
  }
  if (response.status === 204) {
    return undefined as T;
  }
  return (await response.json()) as T;
}

/* ---------------------------------- Auth ---------------------------------- */

export interface AuthCredentials {
  email: string;
  password: string;
}

export interface RegisterInput extends AuthCredentials {
  full_name: string;
}

export const api = {
  health: () => request<{ status: string; db: string }>("/api/v1/health"),

  register: (input: RegisterInput) =>
    request<AuthMeResponse>("/api/v1/auth/register", { method: "POST", body: input }),

  login: (input: AuthCredentials) =>
    request<AuthMeResponse>("/api/v1/auth/login", { method: "POST", body: input }),

  logout: () => request<void>("/api/v1/auth/logout", { method: "POST" }),

  me: () => request<AuthMeResponse>("/api/v1/auth/me"),

  /* ------------------------------- Workspaces ------------------------------ */

  listWorkspaces: () => request<WorkspaceDto[]>("/api/v1/workspaces"),

  switchWorkspace: (workspaceId: string) =>
    request<{ active_workspace_id: string }>("/api/v1/workspaces/switch", {
      method: "POST",
      body: { workspace_id: workspaceId },
    }),

  listMembers: () => request<MemberDto[]>("/api/v1/workspaces/members"),

  inviteMember: (email: string, role: Role) =>
    request<MemberDto>("/api/v1/workspaces/members", {
      method: "POST",
      body: { email, role },
    }),

  updateMemberRole: (userId: string, role: Role) =>
    request<MemberDto>(`/api/v1/workspaces/members/${encodeURIComponent(userId)}`, {
      method: "PATCH",
      body: { role },
    }),

  /* --------------------------------- Audits -------------------------------- */

  listAudits: (limit = 20, offset = 0) =>
    request<AuditSummary[]>(`/api/v1/audits?limit=${limit}&offset=${offset}`),

  getAudit: (id: string) =>
    request<AuditResponse>(`/api/v1/audits/${encodeURIComponent(id)}`),

  deleteAudit: (id: string) =>
    request<{ deleted: boolean }>(`/api/v1/audits/${encodeURIComponent(id)}`, {
      method: "DELETE",
    }),

  shareAudit: (id: string) =>
    request<{ public_token: string }>(
      `/api/v1/audits/${encodeURIComponent(id)}/share`,
      { method: "POST" },
    ),

  revokeShare: (id: string) =>
    request<{ revoked: number }>(`/api/v1/audits/${encodeURIComponent(id)}/share`, {
      method: "DELETE",
    }),

  getPublicReport: (token: string) =>
    request<AuditResponse>(`/api/v1/public/reports/${encodeURIComponent(token)}`),
};

/* ------------------------------- SSE streams ------------------------------- */

export interface AuditStreamHandlers {
  onStep: (event: AuditStepEvent) => void;
}

/** Parses a `text/event-stream` response body into SSE events. */
async function consumeSse(
  response: Response,
  onEvent: (eventName: string, data: string) => void,
): Promise<void> {
  const reader = response.body?.getReader();
  if (!reader) {
    throw new ApiError("stream_failed", "The audit stream could not be opened.", 500);
  }
  const decoder = new TextDecoder();
  let buffer = "";

  for (;;) {
    const { done, value } = await reader.read();
    if (done) break;
    buffer += decoder.decode(value, { stream: true });

    // SSE frames are separated by a blank line.
    let separator = buffer.indexOf("\n\n");
    while (separator !== -1) {
      const frame = buffer.slice(0, separator);
      buffer = buffer.slice(separator + 2);
      separator = buffer.indexOf("\n\n");

      let eventName = "message";
      const dataLines: string[] = [];
      for (const line of frame.split("\n")) {
        if (line.startsWith("event:")) {
          eventName = line.slice(6).trim();
        } else if (line.startsWith("data:")) {
          dataLines.push(line.slice(5).trim());
        }
      }
      if (dataLines.length > 0) {
        onEvent(eventName, dataLines.join("\n"));
      }
    }
  }
}

async function runAuditStream(
  path: string,
  body: unknown,
  handlers: AuditStreamHandlers,
): Promise<AuditResponse> {
  const response = await fetch(`${API_BASE}${path}`, {
    method: "POST",
    credentials: "include",
    headers: { "content-type": "application/json", accept: "text/event-stream" },
    body: JSON.stringify(body),
  });

  if (!response.ok) {
    let code = "request_failed";
    let message = `Request failed (HTTP ${response.status}).`;
    try {
      const parsed = (await response.json()) as {
        error?: { code?: string; message?: string };
      };
      code = parsed.error?.code ?? code;
      message = parsed.error?.message ?? message;
    } catch {
      // keep generic
    }
    throw new ApiError(code, message, response.status);
  }

  let result: AuditResponse | null = null;
  let streamError: ApiError | null = null;

  await consumeSse(response, (eventName, data) => {
    if (eventName === "step") {
      handlers.onStep(JSON.parse(data) as AuditStepEvent);
    } else if (eventName === "result") {
      result = JSON.parse(data) as AuditResponse;
    } else if (eventName === "error") {
      const parsed = JSON.parse(data) as { code: string; message: string };
      streamError = new ApiError(parsed.code, parsed.message, 502);
    }
  });

  if (streamError) {
    throw streamError;
  }
  if (!result) {
    throw new ApiError(
      "stream_incomplete",
      "The audit stream ended before a result was produced.",
      500,
    );
  }
  return result;
}

/** Anonymous free audit (Turnstile-protected, IP rate-limited). */
export function runFreeAudit(
  input: FreeAuditRequest,
  handlers: AuditStreamHandlers,
): Promise<AuditResponse> {
  return runAuditStream("/api/v1/audits/free", input, handlers);
}

/** Authenticated workspace audit (saved to the active workspace). */
export function runWorkspaceAudit(
  input: AuditRequest,
  handlers: AuditStreamHandlers,
): Promise<AuditResponse> {
  return runAuditStream("/api/v1/audits", input, handlers);
}

/** Builds the public share URL for a token. */
export function publicReportUrl(token: string): string {
  return `${window.location.origin}/r/${token}`;
}
