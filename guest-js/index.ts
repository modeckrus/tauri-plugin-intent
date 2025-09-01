import { invoke } from "@tauri-apps/api/core";

export interface IntentExtra {
  [key: string]: string | number | boolean | string[] | number[];
}

export interface OpenIntentOptions {
  action: string;
  data?: string;
  category?: string;
  mimeType?: string;
  packageName?: string;
  className?: string;
  flags?: string[];
  extras?: IntentExtra;
}

export interface OpenIntentResponse {
  success: boolean;
  error?: string;
}

/**
 * Opens an Android Intent with the specified options.
 * On desktop platforms, this will attempt to use system default handlers for supported actions.
 *
 * @param options - The intent options
 * @returns Promise that resolves to the result of the intent operation
 *
 * @example
 * ```typescript
 * // Open a phone dialer
 * await openIntent({
 *   action: 'android.intent.action.VIEW',
 *   data: 'tel:+1234567890'
 * });
 *
 * // Open a URL
 * await openIntent({
 *   action: 'android.intent.action.VIEW',
 *   data: 'https://example.com'
 * });
 *
 * // Send an email
 * await openIntent({
 *   action: 'android.intent.action.SEND',
 *   mimeType: 'text/plain',
 *   extras: {
 *     'android.intent.extra.EMAIL': ['recipient@example.com'],
 *     'android.intent.extra.SUBJECT': 'Hello',
 *     'android.intent.extra.TEXT': 'This is the message body'
 *   }
 * });
 * ```
 */
export async function openIntent(
  options: OpenIntentOptions,
): Promise<OpenIntentResponse> {
  return await invoke<OpenIntentResponse>("plugin:intent|open_intent", {
    payload: options,
  });
}

/**
 * Convenience function to open a phone dialer with the specified number.
 *
 * @param phoneNumber - The phone number to dial (e.g., '+1234567890')
 * @returns Promise that resolves to the result of the intent operation
 */
export async function openPhoneDialer(
  phoneNumber: string,
): Promise<OpenIntentResponse> {
  return openIntent({
    action: "android.intent.action.VIEW",
    data: `tel:${phoneNumber}`,
  });
}

/**
 * Convenience function to open a URL in the default browser or app.
 *
 * @param url - The URL to open
 * @returns Promise that resolves to the result of the intent operation
 */
export async function openUrl(url: string): Promise<OpenIntentResponse> {
  return openIntent({
    action: "android.intent.action.VIEW",
    data: url,
  });
}

/**
 * Convenience function to send an email.
 *
 * @param options - Email options
 * @returns Promise that resolves to the result of the intent operation
 */
export async function sendEmail(options: {
  to?: string[];
  cc?: string[];
  bcc?: string[];
  subject?: string;
  body?: string;
}): Promise<OpenIntentResponse> {
  const extras: IntentExtra = {};

  if (options.to) extras["android.intent.extra.EMAIL"] = options.to;
  if (options.cc) extras["android.intent.extra.CC"] = options.cc;
  if (options.bcc) extras["android.intent.extra.BCC"] = options.bcc;
  if (options.subject) extras["android.intent.extra.SUBJECT"] = options.subject;
  if (options.body) extras["android.intent.extra.TEXT"] = options.body;

  return openIntent({
    action: "android.intent.action.SEND",
    mimeType: "text/plain",
    extras,
  });
}

/**
 * Convenience function to send an SMS message.
 *
 * @param phoneNumber - The phone number to send SMS to
 * @param message - The message content
 * @returns Promise that resolves to the result of the intent operation
 */
export async function sendSms(
  phoneNumber: string,
  message?: string,
): Promise<OpenIntentResponse> {
  const extras: IntentExtra = {};
  if (message) extras["sms_body"] = message;

  return openIntent({
    action: "android.intent.action.VIEW",
    data: `sms:${phoneNumber}`,
    extras,
  });
}
