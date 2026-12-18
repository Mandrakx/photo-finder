export type AnalysisErrorDetails = {
  code: string;
  correlationId: string;
};

export function analysisErrorDetails(error: unknown): AnalysisErrorDetails | undefined {
  let value: unknown = error;
  if (typeof value === 'string') {
    try { value = JSON.parse(value); } catch { return undefined; }
  }
  if (!value || typeof value !== 'object') return undefined;
  const record = value as Record<string, unknown>;
  const code = record.code;
  const correlationId = record.correlation_id ?? record.correlationId;
  if (typeof code !== 'string' || !/^[A-Z][A-Z0-9_]{1,63}$/.test(code)
    || typeof correlationId !== 'string'
    || !/^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i.test(correlationId)) {
    return undefined;
  }
  return { code, correlationId };
}
