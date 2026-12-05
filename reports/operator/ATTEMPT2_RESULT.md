# Attempt 2 executed (2026-12-04 12:19 JST)

- QEMU exit 0, guest powered off cleanly. Score verdict: FAIL.
- Stage 2 reached, then 47530005 dead0001, GB202_R595_ATTEMPT_FAIL. Stage 3 never appeared.
- New diagnostics captured: 47530007 00050005, plus state dump notes 47530030-47530077 (notably 47530034 00000180, 47530035 818787f7, 4753003a 03000000, 47530044-46 0000100c, 47530047 00001001).
- Log: reports/blackwell-gb202-r595-attempt-serial.log (attempt 1 preserved as attempt1-serial.log).
- Tasks: score and analyze, decode the failing step and NvStatus, write the analysis to reports/, and rebuild with gsp_bringup.rs:2318 set back to false as planned.
- GPU is still on vfio-pci, desktop stopped; operator returns the GPU afterwards by the FLR procedure. No third attempt without separate approval.
