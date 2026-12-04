import { GGenError } from "./errors.ts";
import type { components } from "./openapi.ts";

type S = components["schemas"];

export type Health = S["Health"];
export type Job = S["Job"];
export type JobRequest = S["JobRequest"];
export type JobStatus = S["JobStatus"];
export type JobSummary = S["JobSummary"];
export type OperationDefinition = S["OperationDefinition"];
export type Upload = S["Upload"];
export type UploadId = S["UploadId"];
export type MediaType = Upload["mediaType"];

export type BinaryInput = Uint8Array | ArrayBuffer | Blob;

export interface GGenClientOptions {
  baseUrl: string | URL;
  apiKey?: string | undefined;
  fetch?: typeof fetch | undefined;
}

export interface RequestOptions {
  signal?: AbortSignal | undefined;
}

export interface GetJobOptions extends RequestOptions {
  since?: number | undefined;
  waitMs?: number | undefined;
}

const STATUS_CODES: Record<number, S["ErrorCode"]> = {
  401: "UNAUTHORIZED",
  404: "NOT_FOUND",
  408: "REQUEST_TIMEOUT",
  409: "JOB_CONFLICT",
  413: "PAYLOAD_TOO_LARGE",
  422: "INPUT_INVALID",
};

export function isTerminal(status: JobStatus): boolean {
  return status === "succeeded" || status === "failed" || status === "cancelled";
}

async function toBytes(data: BinaryInput): Promise<Uint8Array<ArrayBuffer>> {
  if (data instanceof Blob) return new Uint8Array(await data.arrayBuffer());
  return new Uint8Array(data instanceof ArrayBuffer ? data.slice(0) : data);
}

async function digest(bytes: Uint8Array<ArrayBuffer>): Promise<UploadId> {
  const hash = new Uint8Array(await crypto.subtle.digest("SHA-256", bytes));
  return `sha256:${Array.from(hash, (b) => b.toString(16).padStart(2, "0")).join("")}`;
}

export async function uploadId(data: BinaryInput): Promise<UploadId> {
  return digest(await toBytes(data));
}

/** HTTP client of `ggen serve`. */
export class GGenClient {
  readonly baseUrl: URL;
  readonly #apiKey: string | undefined;
  readonly #fetch: typeof fetch;

  constructor(options: GGenClientOptions) {
    const base = new URL(options.baseUrl);
    if (!base.pathname.endsWith("/")) base.pathname += "/";
    this.baseUrl = base;
    this.#apiKey = options.apiKey;
    this.#fetch = options.fetch ?? ((input, init) => fetch(input, init));
  }

  health(options?: RequestOptions): Promise<Health> {
    return this.#json("GET", "v1/health", options);
  }

  async operations(options?: RequestOptions): Promise<OperationDefinition[]> {
    const body = await this.#json<{ operations: OperationDefinition[] }>(
      "GET",
      "v1/operations",
      options,
    );
    return body.operations;
  }

  unload(options?: RequestOptions): Promise<Health> {
    return this.#json("POST", "v1/unload", options);
  }

  async submitJob(
    jobId: string,
    request: JobRequest,
    options?: RequestOptions,
  ): Promise<{ job: Job; created: boolean }> {
    const response = await this.#request("PUT", jobPath(jobId), options, {
      body: JSON.stringify(request),
      headers: { "Content-Type": "application/json" },
    });
    return { job: (await response.json()) as Job, created: response.status === 201 };
  }

  async listJobs(
    options: RequestOptions & { status?: readonly JobStatus[] } = {},
  ): Promise<JobSummary[]> {
    const query = new URLSearchParams();
    if (options.status?.length) query.set("status", options.status.join(","));
    const body = await this.#json<{ jobs: JobSummary[] }>(
      "GET",
      withQuery("v1/jobs", query),
      options,
    );
    return body.jobs;
  }

  getJob(jobId: string, options: GetJobOptions = {}): Promise<Job> {
    const query = new URLSearchParams();
    if (options.since !== undefined) query.set("since", String(options.since));
    if (options.waitMs !== undefined) query.set("waitMs", String(options.waitMs));
    return this.#json("GET", withQuery(jobPath(jobId), query), options);
  }

  cancelJob(jobId: string, options?: RequestOptions): Promise<Job> {
    return this.#json("POST", `${jobPath(jobId)}/cancel`, options);
  }

  async deleteJob(jobId: string, options?: RequestOptions): Promise<void> {
    await this.#request("DELETE", jobPath(jobId), options);
  }

  async getJobLog(
    jobId: string,
    options: RequestOptions & { offset?: number } = {},
  ): Promise<{ data: Uint8Array; nextOffset: number }> {
    const query = new URLSearchParams();
    if (options.offset !== undefined) query.set("offset", String(options.offset));
    const response = await this.#request("GET", withQuery(`${jobPath(jobId)}/log`, query), options);
    return {
      data: new Uint8Array(await response.arrayBuffer()),
      nextOffset: Number(response.headers.get("X-Next-Offset")),
    };
  }

  /** The output `name`, or item `index` of an `images` output. */
  async getJobOutput(
    jobId: string,
    name: string,
    index?: number,
    options?: RequestOptions,
  ): Promise<ReadableStream<Uint8Array>> {
    const item = index === undefined ? "" : `/${index}`;
    const path = `${jobPath(jobId)}/outputs/${encodeURIComponent(name)}${item}`;
    const response = await this.#request("GET", path, options);
    return response.body ?? new Blob().stream();
  }

  async listUploads(options?: RequestOptions): Promise<Upload[]> {
    return (await this.#json<{ uploads: Upload[] }>("GET", "v1/uploads", options)).uploads;
  }

  async putUpload(
    data: BinaryInput,
    mediaType: MediaType,
    options?: RequestOptions,
  ): Promise<Upload> {
    const bytes = await toBytes(data);
    const response = await this.#request("PUT", uploadPath(await digest(bytes)), options, {
      body: bytes,
      headers: { "Content-Type": mediaType },
    });
    return (await response.json()) as Upload;
  }

  async hasUpload(id: UploadId, options?: RequestOptions): Promise<boolean> {
    return (await this.#request("HEAD", uploadPath(id), options, {}, [404])).ok;
  }

  async deleteUpload(id: UploadId, options?: RequestOptions): Promise<void> {
    await this.#request("DELETE", uploadPath(id), options);
  }

  async #json<T>(method: string, path: string, options?: RequestOptions): Promise<T> {
    return (await (await this.#request(method, path, options)).json()) as T;
  }

  async #request(
    method: string,
    path: string,
    options: RequestOptions = {},
    init: { body?: BodyInit; headers?: Record<string, string> } = {},
    allowed: number[] = [],
  ): Promise<Response> {
    const headers = new Headers(init.headers);
    if (this.#apiKey !== undefined) headers.set("Authorization", `Bearer ${this.#apiKey}`);
    const response = await this.#fetch(new URL(path, this.baseUrl), {
      method,
      headers,
      body: init.body ?? null,
      signal: options.signal ?? null,
    });
    if (response.ok || allowed.includes(response.status)) return response;
    const status = response.status;
    const text = await response.text().catch(() => "");
    let detail: S["ErrorDetail"] | undefined;
    try {
      detail = (JSON.parse(text) as S["Error"]).error;
    } catch {}
    if (detail) {
      throw new GGenError(detail.code, detail.message, { field: detail.field, status });
    }
    throw new GGenError(STATUS_CODES[status] ?? "INTERNAL", text || `HTTP ${status}`, { status });
  }
}

function jobPath(jobId: string): string {
  return `v1/jobs/${encodeURIComponent(jobId)}`;
}

function uploadPath(id: UploadId): string {
  return `v1/uploads/${encodeURIComponent(id)}`;
}

function withQuery(path: string, query: URLSearchParams): string {
  const search = query.toString();
  return search ? `${path}?${search}` : path;
}
