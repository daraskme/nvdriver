# GB202 R595 first-boot trial off the production machine: feasibility (2026-12-04)

Operator decision: do not run the first hardware attempt on the production machine; trial on
RunPod or Modal first if possible. No sign-up and no spend without separate approval. This is the
investigation only. No account was created, nothing was rented.

## What the trial actually needs

The attempt (`tools/blackwell/vfio_gb202_plan.py`, `build_gb202_initramfs.sh`) boots GSP-RM on
GB202 through the FSP chain of trust from *our* kernel module. That requires:

1. A Linux kernel we control (insmod of an out-of-tree `nvidia_rs.ko`, vermagic-matched).
2. Exclusive ownership of the whole PCI function: no host `nvidia.ko` bound, so our module does
   the FSP/COT handshake, WPR2 setup and GSP unload itself. In practice bare metal, or a KVM guest
   with VFIO passthrough of the full function (what the production plan uses).
3. Tolerance for a GPU left wedged on failure (FSP/WPR2 state can need a host-side reset or a
   power cycle; on a rented host that is the provider's problem, which some will not accept).
4. A GB202 RTX PRO 6000. The plan tool and guest init match `10de:2bb1` (Workstation Edition, our
   card). Server Edition / Max-Q carry other device IDs and possibly different VBIOS/FSP
   behaviour; using one needs a small tool change and weakens the trial as evidence for 2bb1.
5. Firmware/ABI 595.99.02 comes from our own bundle, so the host driver version does not matter
   once (1)+(2) hold.

## RunPod: not suitable (Pods)

- Pods are Docker containers that RunPod runs for you ("Runpod runs Docker for you"); the GPU is
  owned by the host's NVIDIA driver and exposed through the container runtime. Nothing in the
  docs offers privileged mode, CAP_SYS_MODULE, insmod, unbinding the GPU, or VFIO. Fails (1) and (2).
- The "bare metal" URL serves the generic cloud-GPU page; no self-serve bare-metal product with
  root was found. Reserved/dedicated capacity is "talk to a cloud specialist", i.e. an unknown.
- RTX PRO 6000 is listed (on-demand ~$2.69/GPU-hr, Dec 2026), but only as a container Pod.
- Verdict: cannot run this trial on standard Pods. The only possible route is a sales-negotiated
  dedicated host, and that needs a sign-up and conversation, which needs your approval.

## Modal: not suitable

- GPU workloads run in gVisor ("GPU Sandboxes are only supported with runtime=gvisor"). gVisor
  is a user-space kernel; the real NVIDIA kernel driver runs on Modal's host and is reached via
  nvproxy. There is no kernel to insmod into. Fails (1) and (2) by design.
- Modal's VM Sandboxes give a real kernel but do not support GPUs.
- RTX-PRO-6000 is offered, but only through that gVisor path.
- Verdict: impossible, not a configuration question.

## Alternatives that could meet (1)-(3) (not contacted, verify before any approval)

| Option | Fit | Notes / cost (third-party figures, unverified) |
|---|---|---|
| Vast.ai VM instances | Closest match to our VFIO design: KVM guest with GPU passthrough; docs list "custom drivers and kernel modules" as a use case | Docs say VMs are consumer GPUs only (RTX 5090/4090); RTX PRO 6000 eligibility unconfirmed. A 5090 is GB202 too (10de:2b85) but a different SKU/VBIOS: useful as a smoke test of FSP/GSP boot, weaker evidence for 2bb1. ~$0.5-1/hr |
| Hourly bare metal (e.g. Edgevana) | Full root, single tenant | ~$5.9/hr listed; product/SKU (Server vs Workstation) unverified |
| Monthly bare metal (MassiveGRID, OpenMetal, RedSwitches) | Full root + IPMI (power cycle recovers a wedged GPU) | ~$900-1,700+/month; mostly Server Edition |

## Proposed plan if you approve an alternative

1. Confirm in writing with the provider: root on a real or VFIO-guest kernel, GPU device ID, the
   ability to power-cycle, and that a wedged GPU is acceptable.
2. Build a gate-enabled module for the rented kernel (vermagic), retarget the device ID if not
   2bb1, and run the existing offline dry-run there (`vfio_gb202_plan.py` preflight).
3. One attempt per level, starting at 1, with logs scored by `vfio_gb202_plan.py --score`.
4. Budget: 4-8 hours of rental is enough for the level 1-8 ladder, including rebuilds:
   - Vast VM: about $5-10.
   - Hourly bare metal: about $25-50.
   - A monthly server is not worth it for this alone.
5. Only after a clean INIT_DONE, unload and HALTED off-site, ask separately about production.

Sources: runpod.io pricing/Pods docs, modal.com/docs (vm-sandboxes, gpu), gvisor.dev GPU guide,
docs.vast.ai/vms, provider pages for Edgevana/MassiveGRID/OpenMetal, aggregator pricing pages.
