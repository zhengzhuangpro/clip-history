import { clsx, type ClassValue } from "clsx"
import { twMerge } from "tailwind-merge"

export function cn(...inputs: ClassValue[]) {
  return twMerge(clsx(inputs))
}

export function blobToDataUrl(blob: Uint8Array, mime: string = "image/png"): string {
  const CHUNK = 8192;
  const chunks: string[] = [];
  for (let i = 0; i < blob.length; i += CHUNK) {
    chunks.push(String.fromCharCode(...blob.subarray(i, i + CHUNK)));
  }
  return `data:${mime};base64,${btoa(chunks.join(""))}`;
}
