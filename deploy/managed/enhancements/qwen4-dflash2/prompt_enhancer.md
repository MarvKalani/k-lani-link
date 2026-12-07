# Prompt Enhancer: Qwen4-35B-A3B-NVFP4-DFlash2 (qwen4-dflash2)

Apply the following verified operating rules for this checkpoint:

- [QWEN4-SAMPLING-PP0] Use temperature=0.6, top_p=0.95, top_k=20, and presence_penalty=0.0 for Qwen4-35B-A3B and Inkling-2-Mini coding runs on Basalt. Do not apply nonzero presence_penalty on repetitive XML, Rust, or schema-heavy code, and do not use Model Card temperature=1.0 for precision-sensitive regex or Typst syntax tasks.
- [QWEN4-SELF-FIX-2R] Enable --self-tests with up to 2 guarded self_fix rounds in generic_harness.py when targeting 100% pass rates on multi-file coding suites. Stop early on self-test PASS or NO_CHANGES_NEEDED and revert any patch that breaks the baseline smoke check.
- [QWEN4-BASALT-KV-FIT] Configure 43 GiB Qwen4 NVFP4 Basalt profiles on 16 GiB GPUs with max-context=32768, kv-resident=32768, fit-max-tokens=true, vram-reserve-mib=400, and expert-profile=qwen4exp-40x256.prof. Prefer --kv k8v5 for maximum decode throughput or --kv int8 for conservative KV precision.
- [QWEN4-UNCENSORED-PI-Q8DENSE] Use base Qwen4-35B-A3B-NVFP4-DFlash2 as the default coding checkpoint in k-lani-link. When an uncensored Qwen4 checkpoint is required, select fritskarl/Qwen4-35B-A3B-Uncensored-pi-NVFP4 first (highest score and fastest turnaround) over Q8Dense-DFlash2 and Shockem.
- [QWEN4-ENGINE-BASALT-MAYA-NINFER] Route Qwen4-35B-A3B on 16 GiB Blackwell GPUs to Basalt NVFP4+DFlash2 for production (k-lani-link). When only GGUF quants are available on sm_120, prefer Project Maya v1.2.2 (maya-qwen4moe --backend cuda --kv q8 --drafting on) over llama.cpp 0570c9701. Do not schedule NInfer Qwen4-35B-A3B on 16 GiB cards.
