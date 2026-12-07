# Prompt Enhancer: Qwen4-35B-A3B-UD-IQ2_XXS (GGUF) (qwen4-gguf)

Apply the following verified operating rules for this checkpoint:

- [QWEN4-LLAMACPP-UB8] When running MoE GGUFs on llama.cpp 0570c9701 with sm_120 GPUs, pass -ub 8 until the upstream mmq.cu:344 bug is fixed. Do not route Qwen4-35B-A3B coding workloads to llama.cpp IQ2_XXS when Basalt NVFP4 is available.
- [QWEN4-ENGINE-BASALT-MAYA-NINFER] Route Qwen4-35B-A3B on 16 GiB Blackwell GPUs to Basalt NVFP4+DFlash2 for production (k-lani-link). When only GGUF quants are available on sm_120, prefer Project Maya v1.2.2 (maya-qwen4moe --backend cuda --kv q8 --drafting on) over llama.cpp 0570c9701. Do not schedule NInfer Qwen4-35B-A3B on 16 GiB cards.
