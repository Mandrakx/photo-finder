export const frontendVersion = 1;

export type Request<T> = { version: 1; id: string; params: T };
export type Response<T> = { version: 1; id: string } & (
  | { result: T; error?: never }
  | { error: PublicError; result?: never }
);
export type PublicError = {
  code: string;
  message: string;
  retryable: boolean;
  correlation_id: string;
};

type Filters = {
  person_ids: string[];
  place_id?: string | null;
  dates?: { start: string; end: string } | null;
  objects: string[];
};
type Pagination = { limit: number; cursor?: string | null };
export type SearchParams = Pagination & (
  | { query: string; filters?: never; visual_text?: never }
  | { filters: Filters; visual_text: string; query?: never }
);
type SearchItem = {
  photo_id: string;
  thumbnail_ref: string;
  availability: "available" | "source_offline" | "missing";
  score: number;
};
type Suggestion = {
  kind: "person" | "place";
  label: string;
  candidates: { id: string; label: string }[];
};
export type SearchPage = {
  visual_text: string;
  filters: Filters;
  suggestions: Suggestion[];
  items: SearchItem[];
  next_cursor: string | null;
};

type ObjectValue = Record<string, unknown>;

function object(value: unknown): value is ObjectValue {
  return value !== null && typeof value === "object" && !Array.isArray(value);
}

function hasKeys(record: ObjectValue, allowed: string[]) {
  return Object.keys(record).every((key) => allowed.includes(key));
}

function token(value: unknown, length = 64): value is string {
  return typeof value === "string" && value.length > 0 && value.length <= length &&
    !/[^A-Za-z0-9_-]/u.test(value);
}

function dates(value: unknown) {
  return object(value) && hasKeys(value, ["start", "end"]) &&
    typeof value.start === "string" && typeof value.end === "string" &&
    /^\d{4}-\d{2}-\d{2}$/u.test(value.start) && value.start.length === 10 &&
    /^\d{4}-\d{2}-\d{2}$/u.test(value.end) && value.end.length === 10 && value.start < value.end;
}

function filters(value: unknown): value is Filters {
  return object(value) && hasKeys(value, ["person_ids", "place_id", "dates", "objects"]) &&
    Array.isArray(value.person_ids) && value.person_ids.every((id) => token(id)) &&
    (value.place_id == null || token(value.place_id)) &&
    (value.dates == null || dates(value.dates)) &&
    Array.isArray(value.objects) && value.objects.every((item) => typeof item === "string");
}

function searchParams(value: unknown): value is SearchParams {
  if (!object(value) || typeof value.limit !== "number" || !Number.isInteger(value.limit) ||
      value.limit < 1 || value.limit > 100 || (value.cursor != null && !token(value.cursor, 2048))) {
    return false;
  }
  if ("query" in value) {
    return typeof value.query === "string" && hasKeys(value, ["query", "limit", "cursor"]);
  }
  return typeof value.visual_text === "string" && filters(value.filters) &&
    hasKeys(value, ["visual_text", "filters", "limit", "cursor"]);
}

function searchItem(value: unknown): value is SearchItem {
  return object(value) && hasKeys(value, ["photo_id", "thumbnail_ref", "availability", "score"]) &&
    token(value.photo_id) && token(value.thumbnail_ref) &&
    (value.availability === "available" || value.availability === "source_offline" ||
      value.availability === "missing") && typeof value.score === "number" && Number.isFinite(value.score);
}

function suggestion(value: unknown): value is Suggestion {
  return object(value) && hasKeys(value, ["kind", "label", "candidates"]) &&
    (value.kind === "person" || value.kind === "place") && typeof value.label === "string" &&
    Array.isArray(value.candidates) && value.candidates.every(
      (candidate: unknown) => object(candidate) && hasKeys(candidate, ["id", "label"]) &&
        token(candidate.id) && typeof candidate.label === "string",
    );
}

function searchPage(value: unknown): value is SearchPage {
  return object(value) && hasKeys(value, ["visual_text", "filters", "suggestions", "items", "next_cursor"]) &&
    typeof value.visual_text === "string" && filters(value.filters) &&
    Array.isArray(value.suggestions) && value.suggestions.every(suggestion) &&
    Array.isArray(value.items) && value.items.every(searchItem) &&
    (value.next_cursor === null || token(value.next_cursor, 2048));
}

function publicError(value: unknown): value is PublicError {
  return object(value) && hasKeys(value, ["code", "message", "retryable", "correlation_id"]) &&
    typeof value.code === "string" && /^[A-Z][A-Z0-9_]*$/u.test(value.code) &&
    !/[^A-Z0-9_]/u.test(value.code) && typeof value.message === "string" &&
    value.message.length > 0 && typeof value.retryable === "boolean" &&
    typeof value.correlation_id === "string" && value.correlation_id.length > 0;
}

export class FrontendContractError extends Error {
  readonly code: "INVALID_REQUEST" | "VERSION_MISMATCH";

  constructor(code: FrontendContractError["code"]) {
    super(code);
    this.code = code;
  }
}

function checkEnvelope(value: unknown): asserts value is ObjectValue & { version: 1; id: string } {
  if (!object(value) || typeof value.version !== "number" ||
      !Number.isInteger(value.version) || value.version < 0 || !token(value.id)) {
    throw new FrontendContractError("INVALID_REQUEST");
  }
  if (value.version !== frontendVersion) {
    throw new FrontendContractError("VERSION_MISMATCH");
  }
}

export function decodeSearchRequest(value: unknown): Request<SearchParams> {
  checkEnvelope(value);
  if (!hasKeys(value, ["version", "id", "params"]) || !searchParams(value.params)) {
    throw new FrontendContractError("INVALID_REQUEST");
  }
  return { version: value.version, id: value.id, params: value.params };
}

export function decodeSearchResponse(value: unknown, expectedId: string): Response<SearchPage> {
  checkEnvelope(value);
  if (value.id === expectedId) {
    if (hasKeys(value, ["version", "id", "result"]) && searchPage(value.result)) {
      return { version: value.version, id: value.id, result: value.result };
    }
    if (hasKeys(value, ["version", "id", "error"]) && publicError(value.error)) {
      return { version: value.version, id: value.id, error: value.error };
    }
  }
  throw new FrontendContractError("INVALID_REQUEST");
}
