import { invoke } from "@tauri-apps/api/core";
import type { AppError, AppErrorCode } from "../types/api";

export class TauriAppError extends Error implements AppError {
  code: AppError["code"];
  constructor(code: AppError["code"], message: string) {
    super(message);
    this.name = "TauriAppError";
    this.code = code;
  }
}

const COMMAND_TIMEOUT_MS = 15000

function normalizeError(error: unknown): TauriAppError {
  if (
    typeof error === "object" &&
    error !== null &&
    "code" in error &&
    "message" in error
  ) {
    const value = error as { code: AppErrorCode; message: string };
    return new TauriAppError(value.code, value.message);
  }
  return new TauriAppError(
    "UNKNOWN",
    "Unable to complete the requested action.",
  );
}

export async function command<T>(
  name: string,
  args?: Record<string, unknown>,
): Promise<T> {
  try {
    let timer: ReturnType<typeof setTimeout> | undefined
    try {
      const timeout = new Promise<never>((_, reject) => {
        timer = setTimeout(() => reject(new TauriAppError('COMMAND_TIMEOUT', 'The desktop runtime did not respond.')), COMMAND_TIMEOUT_MS)
      })
      return await Promise.race([invoke<T>(name, args), timeout])
    } finally {
      if (timer) clearTimeout(timer)
    }
  } catch (error) {
    throw normalizeError(error);
  }
}
