import type { JsonValue } from './types.js';

export class SendyAPIError extends Error {
  readonly name = 'SendyAPIError';
  readonly status: number;
  readonly code?: string;
  readonly response: JsonValue | string | null;

  constructor(message: string, options: { status: number; code?: string; response: JsonValue | string | null }) {
    super(message);
    this.status = options.status;
    this.code = options.code;
    this.response = options.response;
  }
}
