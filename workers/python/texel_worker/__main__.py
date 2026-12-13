"""Entrypoint for `python -m texel_worker`.

Protocol: single UTF-8 JSON line on stdin -> single UTF-8 JSON line on stdout.
All incidental library stdout output is redirected to stderr before imports so
the protocol stream stays strictly machine-readable.
"""
from __future__ import annotations

import base64
import hashlib
import importlib.metadata as importlib_metadata
import json
import os
from pathlib import Path
import sys
from typing import Any

from . import WORKER_VERSION

MAX_OUTPUT_BYTES = 32 * 1024 * 1024
MAX_NOTEBOOK_BYTES = 128 * 1024 * 1024
# Consume the launcher's choice without forwarding it to the user kernel.
_LANG = os.environ.pop("TEXEL_WORKER_LANG", "en")


def _tr(zh: str, en: str, ja: str) -> str:
    return {"zh": zh, "ja": ja}.get(_LANG, en)


def _error(code: str, zh: str, en: str, ja: str) -> list[dict[str, Any]]:
    return [{"code": code, "message": _tr(zh, en, ja), "cell_id": None}]


def _sha256_text(text: str) -> str:
    return hashlib.sha256(text.encode("utf-8")).hexdigest()


def _resolve_within(root: Path, rel: str) -> Path:
    root_real = root.resolve()
    target = (root_real / rel).resolve()
    target.relative_to(root_real)
    return target


def _handle_fingerprint(req: dict[str, Any]) -> dict[str, Any]:
    kernel_name = str(req.get("kernel_name") or "python3")
    pkgs = sorted(
        f"{(d.metadata.get('Name') or '').lower()}=={d.version}"
        for d in importlib_metadata.distributions()
    )
    kernel_hash = "missing"
    try:
        from jupyter_client.kernelspec import KernelSpecManager

        spec = KernelSpecManager().get_kernel_spec(kernel_name)
        kernel_hash = _sha256_text(
            json.dumps({"argv": spec.argv, "env": spec.env, "language": spec.language}, sort_keys=True)
        )
    except Exception:
        kernel_hash = "missing"

    return {
        "version": 1,
        "request_id": req.get("request_id", ""),
        "status": "ok",
        "fingerprint": {
            "worker_version": WORKER_VERSION,
            "python_version": sys.version.split()[0],
            "executable_hash": _sha256_text(sys.executable),
            "kernel_name": kernel_name,
            "kernel_spec_hash": kernel_hash,
            "packages_hash": _sha256_text("\n".join(pkgs)),
        },
        "diagnostics": [],
    }


def _output_size_bytes(output: dict[str, Any]) -> int:
    total = 0
    if "text" in output:
        val = output["text"]
        if isinstance(val, list):
            val = "".join(val)
        total += len(str(val).encode("utf-8"))
    data = output.get("data")
    if isinstance(data, dict):
        for mime, val in data.items():
            if isinstance(val, list):
                val = "".join(str(x) for x in val)
            if isinstance(val, str):
                if mime in ("image/png", "image/jpeg"):
                    try:
                        total += len(base64.b64decode(val.encode("ascii"), validate=False))
                    except Exception:
                        total += len(val.encode("utf-8"))
                else:
                    total += len(val.encode("utf-8"))
            else:
                total += len(json.dumps(val, ensure_ascii=False).encode("utf-8"))
    return total


def _normalize_output(raw: Any) -> dict[str, Any]:
    out = dict(raw)
    kind = out.get("output_type", "")
    if kind == "stream":
        text = out.get("text", "")
        if isinstance(text, list):
            text = "".join(str(x) for x in text)
        return {"output_type": "stream", "name": str(out.get("name", "stdout")), "text": str(text)}
    if kind in ("display_data", "execute_result"):
        data_norm: dict[str, str] = {}
        raw_data = out.get("data") or {}
        if isinstance(raw_data, dict):
            for mime, val in raw_data.items():
                if isinstance(val, list):
                    data_norm[str(mime)] = "".join(str(x) for x in val)
                elif isinstance(val, str):
                    data_norm[str(mime)] = val
                else:
                    data_norm[str(mime)] = json.dumps(val, ensure_ascii=False)
        return {"output_type": kind, "data": data_norm}
    if kind == "error":
        tb = out.get("traceback") or []
        return {
            "output_type": "error",
            "ename": str(out.get("ename", "Error")),
            "evalue": str(out.get("evalue", "")),
            "traceback": [str(line) for line in tb],
        }
    return {"output_type": str(kind)}


def _handle_execute(req: dict[str, Any]) -> dict[str, Any]:
    req_id = str(req.get("request_id", ""))
    project_root = Path(str(req.get("project_root", ".")))
    notebook_rel = str(req.get("notebook", ""))
    cwd_rel = str(req.get("cwd", "."))
    kernel_name = str(req.get("kernel_name", "python3"))
    timeout_sec = int(req.get("timeout_sec", 120))
    eval_flags = req.get("eval_cells")

    try:
        nb_path = _resolve_within(project_root, notebook_rel)
        cwd_path = _resolve_within(project_root, cwd_rel)
    except Exception:
        return {
            "version": 1,
            "request_id": req_id,
            "status": "error",
            "cells": [],
            "diagnostics": _error(
                "E0003",
                "Notebook 或工作目录越出项目根",
                "Notebook or working directory escapes the project root",
                "Notebook または作業ディレクトリがプロジェクトの範囲外です",
            ),
        }

    import nbformat
    from nbclient import NotebookClient
    from nbclient.exceptions import CellExecutionError, CellTimeoutError

    try:
        nb = nbformat.read(nb_path, as_version=4)
    except Exception as exc:
        return {
            "version": 1,
            "request_id": req_id,
            "status": "error",
            "cells": [],
            "diagnostics": _error(
                "E0002",
                f"读取 Notebook 失败：{exc}",
                f"Cannot read notebook ({exc})",
                f"Notebook を読み込めません（{exc}）",
            ),
        }

    # Apply eval=false on in-memory copy only (never mutates disk .ipynb).
    code_idx = 0
    for idx, cell in enumerate(nb.cells):
        if not cell.get("id"):
            cell["id"] = f"cell-{idx}"
        if cell.get("cell_type") == "code":
            should_eval = True
            if isinstance(eval_flags, list) and code_idx < len(eval_flags):
                should_eval = bool(eval_flags[code_idx])
            code_idx += 1
            if not should_eval:
                cell["source"] = "# texel: eval=false\n"
                cell["outputs"] = []
                cell["execution_count"] = None

    client = NotebookClient(
        nb,
        kernel_name=kernel_name,
        timeout=timeout_sec,
        allow_errors=False,
        resources={"metadata": {"path": str(cwd_path)}},
    )
    try:
        client.execute()
    except CellTimeoutError as exc:
        return {
            "version": 1,
            "request_id": req_id,
            "status": "error",
            "cells": [],
            "diagnostics": _error(
                "E0502",
                f"Notebook cell 执行超时：{exc}",
                f"Notebook cell timed out ({exc})",
                f"Notebook のセルがタイムアウトしました（{exc}）",
            ),
        }
    except CellExecutionError as exc:
        msg = f"{exc.ename}: {exc.evalue}" if getattr(exc, "ename", None) else str(exc)
        return {
            "version": 1,
            "request_id": req_id,
            "status": "error",
            "cells": [],
            "diagnostics": _error(
                "E0502",
                f"Notebook 执行错误：{msg}",
                f"Notebook execution failed ({msg})",
                f"Notebook の実行に失敗しました（{msg}）",
            ),
        }
    except Exception as exc:
        return {
            "version": 1,
            "request_id": req_id,
            "status": "error",
            "cells": [],
            "diagnostics": _error(
                "E0502",
                f"Kernel 启动或执行失败：{exc}",
                f"Kernel startup or execution failed ({exc})",
                f"カーネルの起動または実行に失敗しました（{exc}）",
            ),
        }

    total_bytes = 0
    cells_out = []
    for cell in nb.cells:
        if cell.get("cell_type") != "code":
            continue
        cid = str(cell.get("id", ""))
        norm_outputs = []
        for raw_out in cell.get("outputs") or []:
            norm = _normalize_output(raw_out)
            size = _output_size_bytes(norm)
            if size > MAX_OUTPUT_BYTES:
                return {
                    "version": 1,
                    "request_id": req_id,
                    "status": "error",
                    "cells": [],
                    "diagnostics": [{
                        "code": "E0505",
                        "message": _tr(
                            f"单个输出大小（{size} bytes）超过 32 MiB 限制",
                            f"Output ({size} bytes) exceeds the 32 MiB limit",
                            f"単一出力（{size} バイト）が上限の 32 MiB を超えています",
                        ),
                        "cell_id": cid,
                    }],
                }
            total_bytes += size
            if total_bytes > MAX_NOTEBOOK_BYTES:
                return {
                    "version": 1,
                    "request_id": req_id,
                    "status": "error",
                    "cells": [],
                    "diagnostics": [{
                        "code": "E0505",
                        "message": _tr(
                            f"Notebook 输出总大小（{total_bytes} bytes）超过 128 MiB 限制",
                            f"Total notebook output ({total_bytes} bytes) exceeds the 128 MiB limit",
                            f"Notebook の出力合計（{total_bytes} バイト）が上限の 128 MiB を超えています",
                        ),
                        "cell_id": cid,
                    }],
                }
            norm_outputs.append(norm)
        cells_out.append({"cell_id": cid, "outputs": norm_outputs})

    return {
        "version": 1,
        "request_id": req_id,
        "status": "ok",
        "cells": cells_out,
        "diagnostics": [],
    }


def main() -> int:
    # Reserve real stdout exclusively for the single JSON-line response.
    proto_out = sys.stdout
    sys.stdout = sys.stderr

    raw_line = sys.stdin.buffer.readline()
    if not raw_line:
        resp = {
            "version": 1,
            "request_id": "",
            "status": "error",
            "cells": [],
            "diagnostics": _error(
                "E0502",
                "Worker 收到空请求",
                "Empty worker request",
                "ワーカーへの要求が空です",
            ),
        }
    else:
        try:
            req = json.loads(raw_line.decode("utf-8"))
        except Exception as exc:
            resp = {
                "version": 1,
                "request_id": "",
                "status": "error",
                "cells": [],
                "diagnostics": _error(
                    "E0502",
                    f"无效 Worker JSON 请求：{exc}",
                    f"Invalid worker JSON request ({exc})",
                    f"ワーカーへの JSON 要求が無効です（{exc}）",
                ),
            }
        else:
            if not isinstance(req, dict) or req.get("version") != 1:
                resp = {
                    "version": 1,
                    "request_id": str(req.get("request_id", "")) if isinstance(req, dict) else "",
                    "status": "error",
                    "cells": [],
                    "diagnostics": _error(
                        "E0502",
                        "不支持的 Worker 协议版本",
                        "Unsupported worker protocol version",
                        "未対応のワーカープロトコルのバージョンです",
                    ),
                }
            elif req.get("op") == "fingerprint":
                resp = _handle_fingerprint(req)
            elif req.get("op") == "execute":
                resp = _handle_execute(req)
            else:
                resp = {
                    "version": 1,
                    "request_id": str(req.get("request_id", "")),
                    "status": "error",
                    "cells": [],
                    "diagnostics": _error(
                        "E0502",
                        f"未知 Worker op：{req.get('op')}",
                        f"Unknown worker operation {req.get('op')}",
                        f"未知のワーカー操作 {req.get('op')} です",
                    ),
                }

    proto_out.write(json.dumps(resp, ensure_ascii=False) + "\n")
    proto_out.flush()
    return 0 if resp.get("status") == "ok" else 1


if __name__ == "__main__":
    raise SystemExit(main())
