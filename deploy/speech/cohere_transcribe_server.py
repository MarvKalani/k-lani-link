#!/usr/bin/env python3
"""Minimal, privacy-first OpenAI-compatible /v1/audio/transcriptions server for CohereLabs/cohere-transcribe-2.0.

Supports loopback TCP (--host / --port) and private Unix domain sockets (--unix-socket, 0600).
No request bodies, audio data, or transcripts are logged or written to disk for WAV/FLAC/OGG inputs.
"""
from __future__ import annotations

import argparse
from email.parser import BytesParser
from email.policy import default as email_default
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import io
import json
import os
from pathlib import Path
import socket
import socketserver
import threading
import time


SUPPORTED_LANGUAGES = frozenset({
    "ar", "de", "el", "en", "es", "fr", "it", "ja", "ko", "nl", "pl", "pt", "vi", "zh",
})
MAX_UPLOAD_BYTES = 100 * 1024 * 1024  # 100 MiB


def parse_multipart(content_type: str, body: bytes) -> dict[str, tuple[str | None, bytes]]:
    """Parse multipart/form-data using the standard library without touching disk."""
    header = f"Content-Type: {content_type}\r\nMIME-Version: 1.0\r\n\r\n".encode("utf-8")
    msg = BytesParser(policy=email_default).parsebytes(header + body)
    fields: dict[str, tuple[str | None, bytes]] = {}
    if not msg.is_multipart():
        return fields
    for part in msg.iter_parts():
        name = part.get_param("name", header="content-disposition")
        if not name:
            continue
        filename = part.get_filename()
        payload = part.get_payload(decode=True) or b""
        fields[str(name)] = (filename, payload)
    return fields


class CohereTranscriber:
    def __init__(self, model_id: str, device: str = "cuda", dtype_name: str = "bfloat16"):
        import torch
        from transformers import AutoModelForSpeechSeq2Seq, AutoProcessor

        self.model_id = model_id
        self.device = device
        dtype = getattr(torch, dtype_name)
        self.processor = AutoProcessor.from_pretrained(model_id)
        self.model = AutoModelForSpeechSeq2Seq.from_pretrained(
            model_id, dtype=dtype, device_map=device
        )
        self.model.eval()
        self._lock = threading.Lock()
        self._torch = torch

    def transcribe_bytes(self, audio_bytes: bytes, language: str | None = None) -> tuple[str, float]:
        import librosa
        import numpy as np
        import soundfile as sf

        data, sr = sf.read(io.BytesIO(audio_bytes), dtype="float32", always_2d=False)
        if data.ndim > 1:
            data = np.mean(data, axis=1, dtype=np.float32)
        duration_s = float(len(data)) / float(sr) if sr else 0.0
        if sr != 16000:
            data = librosa.resample(data, orig_sr=sr, target_sr=16000)

        lang = language.strip().lower() if language else None
        if lang and lang not in SUPPORTED_LANGUAGES:
            lang = None

        with self._lock:
            inputs = self.processor.apply_transcription_request(
                data, language=lang
            ).to(self.model.device, dtype=self.model.dtype)
            with self._torch.inference_mode():
                outputs = self.model.generate(**inputs)
            text = self.processor.decode(
                outputs,
                skip_special_tokens=True,
                audio_chunk_index=inputs["audio_chunk_index"],
            )[0]
        return text.strip(), duration_s


def make_handler(transcriber: CohereTranscriber, model_alias: str, quiet: bool):
    class Handler(BaseHTTPRequestHandler):
        protocol_version = "HTTP/1.1"

        def log_message(self, format: str, *args) -> None:
            if not quiet:
                super().log_message(format, *args)

        def _send_json(self, status: int, payload: dict) -> None:
            raw = json.dumps(payload, ensure_ascii=False).encode("utf-8")
            self.send_response(status)
            self.send_header("Content-Type", "application/json; charset=utf-8")
            self.send_header("Content-Length", str(len(raw)))
            self.end_headers()
            self.wfile.write(raw)

        def _send_text(self, status: int, text: str) -> None:
            raw = text.encode("utf-8")
            self.send_response(status)
            self.send_header("Content-Type", "text/plain; charset=utf-8")
            self.send_header("Content-Length", str(len(raw)))
            self.end_headers()
            self.wfile.write(raw)

        def do_GET(self) -> None:
            path = self.path.split("?", 1)[0]
            if path in ("/health", "/api/health"):
                self._send_json(200, {
                    "status": "ok",
                    "service": "cohere-transcribe-2.0",
                    "model": model_alias,
                    "device": transcriber.device,
                    "link_privacy": {
                        "version": 1,
                        "application_logs": False,
                        "request_history": False,
                        "diagnostics": False,
                        "remote_images": False,
                    },
                })
                return
            if path in ("/v1/models", "/models"):
                self._send_json(200, {
                    "object": "list",
                    "data": [{
                        "id": model_alias,
                        "object": "model",
                        "owned_by": "CohereLabs",
                        "capability": "transcription",
                    }],
                })
                return
            self._send_json(404, {"error": {"message": "not found"}})

        def do_POST(self) -> None:
            path = self.path.split("?", 1)[0]
            if path != "/v1/audio/transcriptions":
                self._send_json(404, {"error": {"message": "not found"}})
                return
            content_type = self.headers.get("Content-Type", "")
            if "multipart/form-data" not in content_type.lower():
                self._send_json(415, {"error": {"message": "expected multipart/form-data"}})
                return
            try:
                length = int(self.headers.get("Content-Length", "0"))
            except ValueError:
                self._send_json(400, {"error": {"message": "invalid Content-Length"}})
                return
            if length <= 0 or length > MAX_UPLOAD_BYTES:
                self._send_json(413, {"error": {"message": "upload size out of bounds"}})
                return
            body = self.rfile.read(length)
            fields = parse_multipart(content_type, body)
            if "file" not in fields:
                self._send_json(400, {"error": {"message": "missing multipart field 'file'"}})
                return
            _, audio_bytes = fields["file"]
            lang = fields["language"][1].decode("utf-8", "ignore").strip() if "language" in fields else None
            fmt = fields["response_format"][1].decode("utf-8", "ignore").strip().lower() if "response_format" in fields else "json"

            try:
                t0 = time.monotonic()
                text, duration_s = transcriber.transcribe_bytes(audio_bytes, language=lang or None)
                elapsed_ms = round((time.monotonic() - t0) * 1000.0, 1)
            except Exception as exc:
                self._send_json(400, {"error": {"message": f"transcription failed: {type(exc).__name__}"}})
                return

            if fmt == "text":
                self._send_text(200, text + "\n")
            elif fmt == "verbose_json":
                self._send_json(200, {
                    "task": "transcribe",
                    "language": lang or "auto",
                    "duration": round(duration_s, 3),
                    "inference_ms": elapsed_ms,
                    "text": text,
                })
            else:
                self._send_json(200, {"text": text})

    return Handler


class UnixThreadingHTTPServer(socketserver.ThreadingMixIn, socketserver.UnixStreamServer):
    daemon_threads = True
    allow_reuse_address = True


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--model", default="CohereLabs/cohere-transcribe-2.0")
    ap.add_argument("--model-alias", default="cohere-transcribe-2.0")
    ap.add_argument("--device", default="cuda")
    ap.add_argument("--dtype", default="bfloat16", choices=("bfloat16", "float16", "float32"))
    ap.add_argument("--host", default="127.0.0.1")
    ap.add_argument("--port", type=int, default=8192)
    ap.add_argument("--unix-socket", default=None, help="Bind a private 0600 Unix domain socket instead of TCP")
    ap.add_argument("--quiet", action="store_true", help="Suppress HTTP request access logs")
    args = ap.parse_args()

    transcriber = CohereTranscriber(args.model, device=args.device, dtype_name=args.dtype)
    handler = make_handler(transcriber, args.model_alias, quiet=args.quiet)

    if args.unix_socket:
        sock_path = Path(args.unix_socket)
        if not sock_path.is_absolute():
            raise SystemExit("--unix-socket requires an absolute path")
        if sock_path.exists():
            sock_path.unlink()
        old_umask = os.umask(0o177)
        try:
            httpd = UnixThreadingHTTPServer(str(sock_path), handler)
        finally:
            os.umask(old_umask)
        os.chmod(sock_path, 0o600)
        if not args.quiet:
            print(f"[cohere-asr] listening on unix://{sock_path}", flush=True)
    else:
        httpd = ThreadingHTTPServer((args.host, args.port), handler)
        if not args.quiet:
            print(f"[cohere-asr] listening on http://{args.host}:{args.port}/v1/audio/transcriptions", flush=True)

    try:
        httpd.serve_forever()
    except KeyboardInterrupt:
        pass
    finally:
        httpd.server_close()
        if args.unix_socket and Path(args.unix_socket).exists():
            Path(args.unix_socket).unlink(missing_ok=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
