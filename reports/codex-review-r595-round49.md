Reading additional input from stdin...
OpenAI Codex v0.171.0-alpha.13.2
--------
workdir: /mnt/6tb
model: gpt-6.2-astra
provider: openai
approval: never
sandbox: read-only
reasoning effort: high
reasoning summaries: none
session id: 01a245c0-8f25-71b2-a715-a6121f5949c4
--------
user
Adversarial review (round 49). Read-only. Two areas; find real bugs ranked by severity with file:line, no style nits.

A. Driver (Rust kernel module for RTX PRO 6000 GB202, R595 GSP-RM), Codex round 47 item M5: teardown must use exact GPU identity (including 0) under the forwarding lock (nv_rs_rmapi_lock); the wildcard lookup stays for forwarding only. Diff: /tmp/claude-1000/-mnt-6tb-nvdriver/1a833801-850e-4e84-ae13-d90ee6f3a96a/scratchpad/m5.diff (files /mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs, rmapi_node.rs, kernel-open/nvidia/rmapi_node.c). Check every caller of teardown_gsp_rm / teardown_gsp_rm_locked / teardown_all_gsp_sessions for lock state, lock order (rm_api -> nv_rs_rmapi_lock), self-deadlock (calling the acquiring variant while the C caller already holds nv_rs_rmapi_lock), the GV100 deactivate path (bar1_bringup.rs ~757 deactivate_runtime) and whether has_active_session's wildcard is still used for a teardown decision anywhere. Also check whether M5 can now be closed.

B. daraskDSH native video engine /mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src:
 - models/h3/dit.cu Runner::forward + fbc_decide: a first-block residual cache (reimplementation of NoiraDEVIL HyperDrive V4: after block 0 compare residual with the last fully-computed step's, relative L1 over whole seq / audio rows / each latent video frame, threshold 0.15, max 4 consecutive hits, eligible 8%-92% of steps; on hit add the stored tail and skip blocks 1..n). Check buffer aliasing (h0 reused as 'first'), swap(prev,res) correctness, CFG with a negative runner, per-frame indexing (v0, n_video, T; keyframe/ref cond rows), the case where heads() needs state the skipped blocks would produce, stream sync cost.
 - models/h3/sample.cu: per-step dense/sparse attention schedule (dense_first/last, edge_keep mutating sla.keep), eligibility by call index (does any sampler call the model more than once per step? res_multistep, euler), Sla state across keep changes.
 - models/h3/lora.cu: LakonLab pi-H3 adapter support (diffusers names, fc1 SwiGLU half swap, whole-tensor 'set' targets restored from the checkpoint on change).
 - dsh_gen.cu run_h3: engines full / pi / turbo, piflow_sigmas (compare with ComfyUI-piFlow piflow_scheduler.py get_piflow_schedule and ComfyUI ModelSamplingDiscreteFlow.percent_to_sigma for shift 12), defaults.
codex
I’ll trace the driver’s teardown paths and the H3 sampler and cache paths, then check the piFlow schedule against the named implementations. I’ll keep the review read-only and report findings with source locations.
exec
/bin/bash -lc 'cat /tmp/claude-1000/-mnt-6tb-nvdriver/1a833801-850e-4e84-ae13-d90ee6f3a96a/scratchpad/m5.diff' in /mnt/6tb
 succeeded in 0ms:
diff --git a/kernel-open/nvidia/rmapi_node.c b/kernel-open/nvidia/rmapi_node.c
index 7bf0a26..394badf 100644
--- a/kernel-open/nvidia/rmapi_node.c
+++ b/kernel-open/nvidia/rmapi_node.c
@@ -455,6 +455,12 @@ void nv_rs_rmapi_session_lock(void);
 void nv_rs_rmapi_session_unlock(void);
 void nv_rs_rmapi_session_lock(void) { mutex_lock(&nv_rs_rmapi_lock); }
 void nv_rs_rmapi_session_unlock(void) { mutex_unlock(&nv_rs_rmapi_lock); }
+void nv_rs_rmapi_session_assert_held(void);
+void nv_rs_rmapi_session_assert_held(void)
+{
+    lockdep_assert_held(&nv_rs_rmapi_lock);
+    WARN_ON_ONCE(!mutex_is_locked(&nv_rs_rmapi_lock));
+}
 
 void *nv_rs_rmapi_kvzalloc(size_t size)
 {
diff --git a/src/nvidia/kernel/gsp_bringup.rs b/src/nvidia/kernel/gsp_bringup.rs
index 0746387..1534735 100644
--- a/src/nvidia/kernel/gsp_bringup.rs
+++ b/src/nvidia/kernel/gsp_bringup.rs
@@ -1578,6 +1578,15 @@ impl GspSessionPool {
         }
     }
 
+    /// Teardown lookup: the session of exactly `gpu_id`; `0` is a real GPU id here, never a
+    /// wildcard (Codex round 47, M5).
+    fn exact_mut(&mut self, gpu_id: u32) -> Option<&mut LiveGspSession> {
+        self.sessions
+            .iter_mut()
+            .find(|s| s.active && s.gpu_id == gpu_id)
+    }
+
+    /// Forwarding lookup (`0` = "the only live GPU"); never used to tear a session down.
     fn by_gpu_mut(&mut self, gpu_id: u32) -> Option<&mut LiveGspSession> {
         if gpu_id == 0 {
             // "Any GPU" is only unambiguous with exactly one live session; forwarding an RM
@@ -1827,13 +1836,27 @@ pub fn any_active_session() -> bool {
     unsafe { (*ptr::addr_of!(GSP_SESSIONS)).any_active() }
 }
 
-/// Sends `UNLOADING_GUEST_DRIVER` (`0x2f`) and tears down the live GSP-RM session for `gpu_id`.
+/// Sends `UNLOADING_GUEST_DRIVER` (`0x2f`) and tears down the live GSP-RM session of exactly
+/// `gpu_id`, taking the forwarding lock (`nv_rs_rmapi_lock`) for it. Lock order: a caller may
+/// hold the RM API lock, never `nv_rs_rmapi_lock` (use [`teardown_gsp_rm_locked`] then).
 #[inline(never)]
 pub fn teardown_gsp_rm(gpu_id: u32) {
+    let _publish = SessionPublishGuard::acquire();
+    unsafe { teardown_gsp_rm_locked(gpu_id) };
+}
+
+/// As [`teardown_gsp_rm`], for a caller that already holds `nv_rs_rmapi_lock` (RM API node
+/// release, the publish guard of `run_gsp_live_session`). Forwarding reads the pool under the
+/// same lock, so no forwarded call can hold the session's DMA context while it goes, and the
+/// lookup is exact: GPU id 0 is not a wildcard for teardown (Codex round 47, M5).
+///
+/// # Safety
+/// The caller holds `nv_rs_rmapi_lock` (checked with lockdep / a warning in the kernel).
+#[inline(never)]
+pub unsafe fn teardown_gsp_rm_locked(gpu_id: u32) {
+    unsafe { nv_rs_rmapi_session_assert_held() };
     let pool = unsafe { &mut *ptr::addr_of_mut!(GSP_SESSIONS) };
-    // Callers that may run beside ioctl forwarding take `SessionPublishGuard` first
-    // (`run_gsp_live_session`); the GV100 deactivate path keeps its existing contract.
-    if let Some(session) = pool.by_gpu_mut(gpu_id) {
+    if let Some(session) = pool.exact_mut(gpu_id) {
         session.teardown();
     }
 }
@@ -1860,7 +1883,6 @@ pub fn run_gsp_live_session(pci: *mut c_void) {
     // itself has no owner to keep it, so it is torn down again, as before level 9 existed.
     if !unsafe { nv_rs_runtime_current_is_worker(pci) } {
         if !unsafe { nv_rs_runtime_worker_parked(pci) } {
-            let _publish = SessionPublishGuard::acquire();
             teardown_gsp_rm(gpu_id);
         }
         return;
@@ -1870,17 +1892,18 @@ pub fn run_gsp_live_session(pci: *mut c_void) {
     // and takes the lock back when stop is requested.
     unsafe { nv_rs_rm_api_lock() };
     unsafe { nv_rs_runtime_park(pci) };
-    {
-        // Lock order rm_api -> nv_rs_rmapi_lock, as everywhere else.
-        let _publish = SessionPublishGuard::acquire();
-        teardown_gsp_rm(gpu_id);
-    }
+    // Lock order rm_api -> nv_rs_rmapi_lock, as everywhere else.
+    teardown_gsp_rm(gpu_id);
     unsafe { nv_rs_rm_api_unlock() };
 }
 
 /// Tears down all live GSP-RM sessions (sending `UNLOADING_GUEST_DRIVER` on each) during shutdown.
+///
+/// # Safety
+/// The caller holds `nv_rs_rmapi_lock` (the shutdown close of the RM API node).
 #[inline(never)]
-pub fn teardown_all_gsp_sessions() {
+pub unsafe fn teardown_all_gsp_sessions() {
+    unsafe { nv_rs_rmapi_session_assert_held() };
     let pool = unsafe { &mut *ptr::addr_of_mut!(GSP_SESSIONS) };
     for session in pool.sessions.iter_mut() {
         if session.active {
@@ -2444,6 +2467,7 @@ extern "C" {
     fn nv_rs_pci_wait_no_pending(pci: *mut core::ffi::c_void, timeout_us: u32) -> i32;
     fn nv_rs_rmapi_session_lock();
     fn nv_rs_rmapi_session_unlock();
+    fn nv_rs_rmapi_session_assert_held();
 }
 
 /// Holds `nv_rs_rmapi_lock` (the lock RM ioctl forwarding reads the session pool under)
diff --git a/src/nvidia/kernel/rmapi_node.rs b/src/nvidia/kernel/rmapi_node.rs
index 694df72..2f84495 100644
--- a/src/nvidia/kernel/rmapi_node.rs
+++ b/src/nvidia/kernel/rmapi_node.rs
@@ -813,9 +813,9 @@ pub(crate) unsafe fn deactivate_runtime(pci: *mut core::ffi::c_void) {
     }
     let gpu_id = nv_rs_pci_gpu_id(pci);
     if gpu_id != u32::MAX {
-        if crate::gsp_bringup::has_active_session(gpu_id) {
-            crate::gsp_bringup::teardown_gsp_rm(gpu_id);
-        }
+        // Exact GPU, under the forwarding lock (Codex round 47, M5): a GV100 deactivate must
+        // never reach another GPU's R595 session through the "only live GPU" wildcard.
+        crate::gsp_bringup::teardown_gsp_rm(gpu_id);
         (&mut *ptr::addr_of_mut!(LIVE_ENGINES)).deactivate_gpu(gpu_id);
         let node_ptr = RMAPI_NODE_PTR;
         if !node_ptr.is_null() {
@@ -1835,8 +1835,9 @@ pub unsafe extern "C" fn nv_rs_rmapi_gpu_release(node: *mut Node, minor: u32) ->
     let freed = (&mut *node).gpu_release_with(&mut KernelOs, minor) as i32;
     #[cfg(not(nv_rs_edu_guest))]
     if let Some(gpu_id) = (&*node).gpus.gpu_id_of_minor(minor) {
-        if freed > 0 && crate::gsp_bringup::has_active_session(gpu_id) {
-            crate::gsp_bringup::teardown_gsp_rm(gpu_id);
+        // The C caller holds nv_rs_rmapi_lock; exact GPU id (Codex round 47, M5).
+        if freed > 0 && crate::gsp_bringup::has_session_for(gpu_id) {
+            crate::gsp_bringup::teardown_gsp_rm_locked(gpu_id);
         }
     }
     freed

exec
/bin/bash -lc "ls -a /mnt/6tb && rg --files --hidden /mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src | rg '(h3|dsh_gen)'" in /mnt/6tb
exec
/bin/bash -lc "rg --files --hidden -g 'piflow_scheduler.py' -g 'model_sampling.py' -g '*HyperDrive*' -g '"'!node_modules'"' -g '"'!.git'"' /mnt/6tb 2>/dev/null | head -120" in /mnt/6tb
exec
/bin/bash -lc "rg -n 'teardown_gsp_rm|teardown_all_gsp_sessions|has_active_session|deactivate_runtime|nv_rs_rmapi_lock' /mnt/6tb/nvdriver/{src,kernel-open}" in /mnt/6tb
 succeeded in 0ms:
 exited 127 in 0ms:
.
..
.Trash-1000
.pnpm-store
Hy-MT3
Koikatsu
daraskDSH
lost+found
nvdriver
/bin/bash: line 1: rg: command not found
/bin/bash: line 1: rg: command not found

 exited 127 in 0ms:
/bin/bash: line 1: rg: command not found

exec
/bin/bash -lc "cd /mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src && wc -l models/h3/{dit,sample,lora}.cu dsh_gen.cu && grep -nEi 'fbc|runner::forward|heads\\(|runner::runner|n_video|keyframe|"'^struct Runner|sla'"\\.|dense_first|dense_last|edge_keep|res_multistep|piflow|run_h3|h3_engine' models/h3/{dit,sample,lora}.cu dsh_gen.cu" in /mnt/6tb
 succeeded in 0ms:
  774 models/h3/dit.cu
  137 models/h3/sample.cu
  191 models/h3/lora.cu
  805 dsh_gen.cu
 1907 total
models/h3/dit.cu:78:__global__ void fbc_rowsums_k(const bf16* x, const bf16* p, int D, float* diff, float* base) {
models/h3/dit.cu:447:Runner::Runner(const Model& m_, const Tensor& ctx_, const std::vector<int>& tags_, int latent_t, int lat_h, int lat_w,
models/h3/dit.cu:448:               int audio_t, float sv, float sa, bool sla_on, double sla_keep, const std::vector<Keyframe>& keyframes,
models/h3/dit.cu:454:  n_video = (int64_t)T * (H / 2) * (W / 2);
models/h3/dit.cu:457:  for (auto& k : keyframes) {
models/h3/dit.cu:458:    if (k.latent.dim(2) != H || k.latent.dim(3) != W) fail("MiniMax H3: keyframe latents must match the target size");
models/h3/dit.cu:461:  int64_t n_kf = n_cond;  // keyframe rows come first, then the reference pictures
models/h3/dit.cu:468:  seq = v0 + n_video;
models/h3/dit.cu:469:  sla.heads = m.heads, sla.keep = sla_keep;
models/h3/dit.cu:483:  // keyframe rows: _video_grid(vt, frame, cursor + FRAME_RESCALE * frame index), then 0.999 r + 0.001 noise(seed)
models/h3/dit.cu:488:    for (auto& k : keyframes) {
models/h3/dit.cu:563:  const float t_c = std::max(t_v, 0.999f);  // VISUAL_COND_TIMESTEP: keyframe rows stay near clean
models/h3/dit.cu:616:    Tensor rows = Tensor::empty({n_video, K}, CCUDA_F32);
models/h3/dit.cu:617:    size_t nv = (size_t)n_video * K;
models/h3/dit.cu:619:    size_t tot = (size_t)n_video * D;
models/h3/dit.cu:632:void Runner::heads(const Step& S, const Tensor& h, float* out_video, float* out_audio, float audio_scale,
models/h3/dit.cu:647:  head(v0, n_video, S.row_v, m.vout_w, m.vout_b, m.video_c * 4, vrows, y_video);
models/h3/dit.cu:662:void Runner::forward(float sigma, const float* x_video, const float* x_audio, float* out_video, float* out_audio,
models/h3/dit.cu:679:  if (fbc.on) {
models/h3/dit.cu:680:    if (!fbc.h0.defined()) {
models/h3/dit.cu:681:      fbc.h0 = Tensor::empty({seq, D}, CCUDA_BF16), fbc.res = Tensor::empty({seq, D}, CCUDA_BF16);
models/h3/dit.cu:682:      fbc.sums = Tensor::empty({2, seq}, CCUDA_F32);
models/h3/dit.cu:684:    CK(cudaMemcpyAsync(fbc.h0.data(), h.data(), nx * 2, cudaMemcpyDeviceToDevice, st()));
models/h3/dit.cu:692:      sla.run(i, qkv.ptr<bf16>(), seq, fab.ptr<float>(), m.rot, b.q_norm.ptr<bf16>(), b.k_norm.ptr<bf16>(), m.qk_eps,
models/h3/dit.cu:711:    if (i == 0 && fbc.on) {
models/h3/dit.cu:712:      sub_k<<<nblk_of(nx), 256, 0, st()>>>(h.ptr<bf16>(), fbc.h0.ptr<bf16>(), fbc.res.ptr<bf16>(), nx);
models/h3/dit.cu:713:      if (fbc.eligible && fbc.prev.defined() && fbc.tail.defined() && fbc.consecutive < fbc.max_hits &&
models/h3/dit.cu:714:          fbc_decide(D)) {
models/h3/dit.cu:715:        add_k<<<nblk_of(nx), 256, 0, st()>>>(h.ptr<bf16>(), fbc.tail.ptr<bf16>(), nx);
models/h3/dit.cu:716:        fbc.consecutive++, fbc.hits++;
models/h3/dit.cu:720:      CK(cudaMemcpyAsync(fbc.h0.data(), h.data(), nx * 2, cudaMemcpyDeviceToDevice, st()));  // block 0's output
models/h3/dit.cu:723:  if (fbc.on && !cached) {
models/h3/dit.cu:724:    if (!fbc.tail.defined()) fbc.tail = Tensor::empty({seq, D}, CCUDA_BF16), fbc.prev = Tensor::empty({seq, D}, CCUDA_BF16);
models/h3/dit.cu:725:    sub_k<<<nblk_of(nx), 256, 0, st()>>>(h.ptr<bf16>(), fbc.h0.ptr<bf16>(), fbc.tail.ptr<bf16>(), nx);
models/h3/dit.cu:726:    std::swap(fbc.prev, fbc.res);
models/h3/dit.cu:727:    fbc.consecutive = 0, fbc.misses++;
models/h3/dit.cu:730:  heads(S, h, out_video, out_audio, audio_scale);
models/h3/dit.cu:735:bool Runner::fbc_decide(int D) {
models/h3/dit.cu:736:  fbc_rowsums_k<<<(unsigned)seq, 256, 0, st()>>>(fbc.res.ptr<bf16>(), fbc.prev.ptr<bf16>(), D, fbc.sums.ptr<float>(),
models/h3/dit.cu:737:                                                 fbc.sums.ptr<float>() + seq);
models/h3/dit.cu:739:  CK(cudaMemcpyAsync(hs.data(), fbc.sums.data(), hs.size() * 4, cudaMemcpyDeviceToHost, st()));
models/h3/dit.cu:750:  if (fbc.temporal && T > 0 && n_video % T == 0) {
models/h3/dit.cu:751:    const int64_t per = n_video / T;
models/h3/dit.cu:754:  fbc.last_score = (float)score;
models/h3/dit.cu:755:  return std::isfinite(score) && score <= fbc.threshold;
models/h3/sample.cu:83:                                    positive ? o.keyframes : std::vector<Keyframe>{}, o.seed,
models/h3/sample.cu:91:    if (r) r->fbc.on = o.fbc, r->fbc.threshold = o.fbc_threshold, r->fbc.max_hits = o.fbc_max_hits;
models/h3/sample.cu:94:  int call = 0;  // one model call per step (euler / res_multistep first order)
models/h3/sample.cu:99:      const bool dense = k < o.dense_first || k >= nsteps - o.dense_last;
models/h3/sample.cu:102:        r->use_sla = !dense || o.edge_keep > 0;
models/h3/sample.cu:103:        r->sla.keep = dense ? o.edge_keep : o.sla_keep;
models/h3/sample.cu:106:    if (o.fbc) {
models/h3/sample.cu:108:      const bool el = frac >= o.fbc_start && frac <= o.fbc_end;
models/h3/sample.cu:109:      rp->fbc.eligible = el;
models/h3/sample.cu:110:      if (rn) rn->fbc.eligible = el;
models/h3/sample.cu:129:  if (o.fbc) fprintf(stderr, ", block cache %d full / %d reused", rp->fbc.misses, rp->fbc.hits);
dsh_gen.cu:5://   h3     video  mode i2v (first / last frame keyframes) or ref (reference pictures), plus plain t2v
dsh_gen.cu:14:// keyframe / reference encoder is resident instead of being reloaded per job, prompt encodings are cached, and the
dsh_gen.cu:372:// pi-Flow scheduler (ComfyUI-piFlow piflow_scheduler.py): raw t from max_raw_t down to a final step scaled by
dsh_gen.cu:374:std::vector<float> piflow_sigmas(int steps, float shift, float max_raw_t = 1.f, float min_raw_t = 0.f,
dsh_gen.cu:408:// The single-frame 3D-CNN encoder of a VAE file (H3 video VAE or P-H3 VAE): keyframes, references, edit inputs.
dsh_gen.cu:436:JVal run_h3(const Job& job) {
dsh_gen.cu:460:  // ---- conditioning pictures: i2v keyframes or ref pictures (Qwen sees them as <Picture i>)
dsh_gen.cu:462:  std::vector<h3::Keyframe> keyframes;
dsh_gen.cu:476:      keyframes.push_back({encode_latent(*enc, pics.images[i], false), pics.anchor[i]});
dsh_gen.cu:544:    o.sigmas = piflow_sigmas(steps, o.shift_v);
dsh_gen.cu:549:    o.sampler = job.str("sampler", "res_multistep");
dsh_gen.cu:562:  o.dense_first = (int)job.num("dense_first", pi && big ? 1 : edge), o.dense_last = (int)job.num("dense_last", edge);
dsh_gen.cu:565:  o.edge_keep = job.num("edge_keep_percent", full && big ? 40.0 : 0.0) / 100.0;
dsh_gen.cu:566:  o.fbc = job.num("block_cache", full ? 1 : 0) != 0;
dsh_gen.cu:567:  o.fbc_threshold = (float)job.num("block_cache_threshold", 0.15);
dsh_gen.cu:568:  o.fbc_max_hits = (int)job.num("block_cache_max_hits", 4);
dsh_gen.cu:570:  o.keyframes = keyframes;
dsh_gen.cu:708:  else if (model == "h3" && kind == "video") r = run_h3(job);

exec
/bin/bash -lc "cd /mnt/6tb/nvdriver && grep -rnE --include='*.rs' --include='*.c' 'teardown_gsp_rm|teardown_all_gsp_sessions|has_active_session\\(|deactivate_runtime\\(|nv_rs_rmapi_lock' src kernel-open" in /mnt/6tb
 succeeded in 0ms:
src/nvidia/kernel/gsp_bringup.rs:781:/// Live PCI BAR0 + sequencer host used by `GspRpcSession` under `nv_rs_rmapi_lock`.
src/nvidia/kernel/gsp_bringup.rs:1823:pub fn has_active_session(gpu_id: u32) -> bool {
src/nvidia/kernel/gsp_bringup.rs:1840:/// `gpu_id`, taking the forwarding lock (`nv_rs_rmapi_lock`) for it. Lock order: a caller may
src/nvidia/kernel/gsp_bringup.rs:1841:/// hold the RM API lock, never `nv_rs_rmapi_lock` (use [`teardown_gsp_rm_locked`] then).
src/nvidia/kernel/gsp_bringup.rs:1843:pub fn teardown_gsp_rm(gpu_id: u32) {
src/nvidia/kernel/gsp_bringup.rs:1845:    unsafe { teardown_gsp_rm_locked(gpu_id) };
src/nvidia/kernel/gsp_bringup.rs:1848:/// As [`teardown_gsp_rm`], for a caller that already holds `nv_rs_rmapi_lock` (RM API node
src/nvidia/kernel/gsp_bringup.rs:1854:/// The caller holds `nv_rs_rmapi_lock` (checked with lockdep / a warning in the kernel).
src/nvidia/kernel/gsp_bringup.rs:1856:pub unsafe fn teardown_gsp_rm_locked(gpu_id: u32) {
src/nvidia/kernel/gsp_bringup.rs:1878:    if !has_active_session(gpu_id) {
src/nvidia/kernel/gsp_bringup.rs:1886:            teardown_gsp_rm(gpu_id);
src/nvidia/kernel/gsp_bringup.rs:1895:    // Lock order rm_api -> nv_rs_rmapi_lock, as everywhere else.
src/nvidia/kernel/gsp_bringup.rs:1896:    teardown_gsp_rm(gpu_id);
src/nvidia/kernel/gsp_bringup.rs:1903:/// The caller holds `nv_rs_rmapi_lock` (the shutdown close of the RM API node).
src/nvidia/kernel/gsp_bringup.rs:1905:pub unsafe fn teardown_all_gsp_sessions() {
src/nvidia/kernel/gsp_bringup.rs:1935:    // `&mut LinuxDma` per call, under `nv_rs_rmapi_lock`); the R580 page-ring queue is built
src/nvidia/kernel/gsp_bringup.rs:2473:/// Holds `nv_rs_rmapi_lock` (the lock RM ioctl forwarding reads the session pool under)
src/nvidia/kernel/rmapi_node.rs:59:    // SAFETY: `ControlNode` is serialized by `nv_rs_rmapi_lock`, and `EMPTY` is an
src/nvidia/kernel/rmapi_node.rs:810:pub(crate) unsafe fn deactivate_runtime(pci: *mut core::ffi::c_void) {
src/nvidia/kernel/rmapi_node.rs:818:        crate::gsp_bringup::teardown_gsp_rm(gpu_id);
src/nvidia/kernel/rmapi_node.rs:1048:/// `nv_rs_rmapi_lock`: disables/preempts the faulting TSG, rebuilds the runlist, clears
src/nvidia/kernel/rmapi_node.rs:1053:/// Caller holds `nv_rs_rmapi_lock`. `ch_out` and `tsg_out` are optional writable pointers.
src/nvidia/kernel/rmapi_node.rs:1400:/// against the live `ControlNode` (caller holds `nv_rs_rmapi_lock`).
src/nvidia/kernel/rmapi_node.rs:1644:            crate::gsp_bringup::teardown_all_gsp_sessions();
src/nvidia/kernel/rmapi_node.rs:1838:        // The C caller holds nv_rs_rmapi_lock; exact GPU id (Codex round 47, M5).
src/nvidia/kernel/rmapi_node.rs:1840:            crate::gsp_bringup::teardown_gsp_rm_locked(gpu_id);
src/nvidia/kernel/bar1_bringup.rs:757:            crate::rmapi_node::deactivate_runtime(pci);
kernel-open/nvidia/rmapi_node.c:85:static DEFINE_MUTEX(nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:110:     * once under nv_rs_rmapi_lock and published through `valid`; it then stays for the
kernel-open/nvidia/rmapi_node.c:143:/* Indexed by the minor number the Rust table gave the GPU; guarded by nv_rs_rmapi_lock. */
kernel-open/nvidia/rmapi_node.c:163: * nv_rs_rmapi_lock, from an ioctl or a release of one of this driver's RM API nodes; none
kernel-open/nvidia/rmapi_node.c:410: * Runs outside nv_rs_rmapi_lock in a sleepable context.
kernel-open/nvidia/rmapi_node.c:432: * Called on both control-fd and per-GPU device-fd close after nv_rs_rmapi_lock
kernel-open/nvidia/rmapi_node.c:451: * forward through it: the session pool is read under nv_rs_rmapi_lock. Taken by the GPU's
kernel-open/nvidia/rmapi_node.c:453: * never take the RM API lock, so the order is rm_api -> nv_rs_rmapi_lock. */
kernel-open/nvidia/rmapi_node.c:456:void nv_rs_rmapi_session_lock(void) { mutex_lock(&nv_rs_rmapi_lock); }
kernel-open/nvidia/rmapi_node.c:457:void nv_rs_rmapi_session_unlock(void) { mutex_unlock(&nv_rs_rmapi_lock); }
kernel-open/nvidia/rmapi_node.c:461:    lockdep_assert_held(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:462:    WARN_ON_ONCE(!mutex_is_locked(&nv_rs_rmapi_lock));
kernel-open/nvidia/rmapi_node.c:936: * here; fput of a user task defers the final release, which takes nv_rs_rmapi_lock. */
kernel-open/nvidia/rmapi_node.c:1059: * Caller holds nv_rs_rmapi_lock, preventing concurrent release of that owner. */
kernel-open/nvidia/rmapi_node.c:1091: * holds nv_rs_rmapi_lock, which also keeps the GPU from being removed meanwhile. */
kernel-open/nvidia/rmapi_node.c:1121:    mutex_lock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1124:    mutex_unlock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1132:    mutex_lock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1137:    mutex_unlock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1150:    mutex_lock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1158:    mutex_unlock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1163:     * and per-GPU device-fd closes run through here), outside nv_rs_rmapi_lock. */
kernel-open/nvidia/rmapi_node.c:1189: * nv_rs_rmapi_lock held. */
kernel-open/nvidia/rmapi_node.c:1214:    mutex_lock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1222:    mutex_unlock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1237:    mutex_lock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1243:    mutex_unlock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1260:    mutex_lock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1264:    mutex_unlock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1297:    mutex_lock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1311:    mutex_unlock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1377:    if (mutex_lock_interruptible(&nv_rs_rmapi_lock)) {
kernel-open/nvidia/rmapi_node.c:1393:    mutex_unlock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1426:    if (mutex_lock_interruptible(&nv_rs_rmapi_lock)) {
kernel-open/nvidia/rmapi_node.c:1449:    mutex_unlock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1580: * Caller must hold `nv_rs_rmapi_lock` so the file context stays alive. */
kernel-open/nvidia/rmapi_node.c:1642:    mutex_lock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1648:    mutex_unlock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1659:    mutex_lock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1677:    mutex_unlock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1680:        mutex_lock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1683:        mutex_unlock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1713:    mutex_lock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1724:    mutex_unlock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1733:    mutex_lock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1745:    mutex_unlock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1760:    mutex_lock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1782:    mutex_unlock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1813:    mutex_lock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1819:    mutex_unlock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1827:    mutex_lock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1832:    mutex_unlock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1845:    mutex_lock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1849:    mutex_unlock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1864:    mutex_lock(&nv_rs_rmapi_lock);
kernel-open/nvidia/rmapi_node.c:1866:    mutex_unlock(&nv_rs_rmapi_lock);

exec
/bin/bash -lc "find /mnt/6tb/daraskDSH /tmp /home/darask -type f \\( -name 'piflow_scheduler.py' -o -name 'model_sampling.py' -o -iname '*hyperdrive*.py' -o -name 'AGENTS.md' \\) 2>/dev/null | head -150" in /mnt/6tb
exec
/bin/bash -lc "nl -ba models/h3/dit.cu | sed -n '65,103p;445,775p'" in /mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
    65	  size_t i = blockIdx.x * (size_t)blockDim.x + threadIdx.x;
    66	  if (i >= n) return;
    67	  size_t r = i / D;
    68	  int c = (int)(i % D);
    69	  float g = __bfloat162float(mod[((size_t)modrow[r] * 6 + gate_c) * D + c]);
    70	  x[i] = __float2bfloat16_rn(__bfloat162float(x[i]) + __bfloat162float(a[i]) * g);
    71	}
    72	// x += a (BF16)
    73	__global__ void sub_k(const bf16* a, const bf16* b, bf16* y, size_t n) {
    74	  size_t i = blockIdx.x * (size_t)blockDim.x + threadIdx.x;
    75	  if (i < n) y[i] = __float2bfloat16_rn(__bfloat162float(a[i]) - __bfloat162float(b[i]));
    76	}
    77	// per row: sum |x - p| and sum |p| (one block per row)
    78	__global__ void fbc_rowsums_k(const bf16* x, const bf16* p, int D, float* diff, float* base) {
    79	  const size_t r = blockIdx.x;
    80	  float sd = 0.f, sb = 0.f;
    81	  for (int c = threadIdx.x; c < D; c += blockDim.x) {
    82	    const float pv = __bfloat162float(p[r * D + c]);
    83	    sd += fabsf(__bfloat162float(x[r * D + c]) - pv), sb += fabsf(pv);
    84	  }
    85	  __shared__ float s1[256], s2[256];
    86	  s1[threadIdx.x] = sd, s2[threadIdx.x] = sb;
    87	  __syncthreads();
    88	  for (int o = blockDim.x / 2; o; o >>= 1) {
    89	    if ((int)threadIdx.x < o) s1[threadIdx.x] += s1[threadIdx.x + o], s2[threadIdx.x] += s2[threadIdx.x + o];
    90	    __syncthreads();
    91	  }
    92	  if (!threadIdx.x) diff[r] = s1[0], base[r] = s2[0];
    93	}
    94	__global__ void add_k(bf16* x, const bf16* a, size_t n) {
    95	  size_t i = blockIdx.x * (size_t)blockDim.x + threadIdx.x;
    96	  if (i < n) x[i] = __float2bfloat16_rn(__bfloat162float(x[i]) + __bfloat162float(a[i]));
    97	}
    98	// y[r, :F] = bf16(bf16(silu(g)) * u) from gu[r] = [g | u]
    99	__global__ void swiglu_k(const bf16* gu, bf16* y, int F, size_t n) {
   100	  size_t i = blockIdx.x * (size_t)blockDim.x + threadIdx.x;
   101	  if (i >= n) return;
   102	  size_t r = i / F;
   103	  int c = (int)(i % F);
   445	}  // namespace
   446	
   447	Runner::Runner(const Model& m_, const Tensor& ctx_, const std::vector<int>& tags_, int latent_t, int lat_h, int lat_w,
   448	               int audio_t, float sv, float sa, bool sla_on, double sla_keep, const std::vector<Keyframe>& keyframes,
   449	               uint64_t seed, const std::vector<Tensor>& ref_images)
   450	    : m(m_), ctx(ctx_), tags(tags_), L((int)ctx_.dim(0)), T(latent_t), H(lat_h), W(lat_w), A(audio_t), shift_v(sv),
   451	      shift_a(sa), use_sla(sla_on) {
   452	  if (H % 2 || W % 2) fail("MiniMax H3: latent height and width must be even");
   453	  if ((int)tags.size() != L) tags.assign(L, 1);
   454	  n_video = (int64_t)T * (H / 2) * (W / 2);
   455	  n_audio = (int64_t)A * 2;
   456	  const int frame_rows = (H / 2) * (W / 2);
   457	  for (auto& k : keyframes) {
   458	    if (k.latent.dim(2) != H || k.latent.dim(3) != W) fail("MiniMax H3: keyframe latents must match the target size");
   459	    n_cond += k.latent.dim(1) * frame_rows;
   460	  }
   461	  int64_t n_kf = n_cond;  // keyframe rows come first, then the reference pictures
   462	  for (auto& r : ref_images) {
   463	    if (r.dim(1) != 1 || r.dim(2) % 2 || r.dim(3) % 2) fail("MiniMax H3: reference pictures must be one even-sized frame");
   464	    n_cond += (r.dim(2) / 2) * (r.dim(3) / 2);
   465	  }
   466	  a0 = L + n_cond;
   467	  v0 = a0 + n_audio;
   468	  seq = v0 + n_video;
   469	  sla.heads = m.heads, sla.keep = sla_keep;
   470	  // positions (t, h, w) per packed row, float64 like PackedLayout, then the BF16 rotation table
   471	  const double area = std::sqrt((double)H * W);
   472	  auto hs = axis(H, area), ws = axis(W, area);
   473	  std::vector<double> pos((size_t)seq * 3, 0.0);
   474	  for (int i = 0; i < L; i++) pos[i * 3] = i;
   475	  // refs pack between the text and the targets: the target timeline starts after their spans (1.0 per picture)
   476	  const double cursor = L + (double)ref_images.size();
   477	  for (int s = 0; s < 2; s++)
   478	    for (int t = 0; t < A; t++) {
   479	      size_t r = (size_t)a0 + (size_t)s * A + t;
   480	      pos[r * 3] = cursor + t, pos[r * 3 + 2] = s == 0 ? ws.front() : ws.back();
   481	    }
   482	  const int hh = H / 2, ww = W / 2;
   483	  // keyframe rows: _video_grid(vt, frame, cursor + FRAME_RESCALE * frame index), then 0.999 r + 0.001 noise(seed)
   484	  if (n_cond) {
   485	    const int K = m.video_c * 4;
   486	    cond_rows = Tensor::empty({n_cond, K}, CCUDA_F32);
   487	    int64_t r0 = 0;
   488	    for (auto& k : keyframes) {
   489	      const int vt = (int)k.latent.dim(1);
   490	      double t0 = cursor + kFrameRescale * k.frame;
   491	      for (int t = 0; t < vt; t++) {
   492	        for (int y = 0; y < hh; y++)
   493	          for (int x = 0; x < ww; x++) {
   494	            size_t r = (size_t)L + r0 + ((size_t)t * hh + y) * ww + x;
   495	            pos[r * 3] = t0, pos[r * 3 + 1] = hs[y], pos[r * 3 + 2] = ws[x];
   496	          }
   497	        t0 += kFrameRescale * kFramePerToken[t % 5];
   498	      }
   499	      const int64_t n = (int64_t)vt * frame_rows;
   500	      float* dst = cond_rows.ptr<float>() + r0 * K;
   501	      size_t nv = (size_t)n * K;
   502	      patchify_k<<<nblk_of(nv), 256, 0, st()>>>(k.latent.ptr<float>(), dst, m.video_c, vt, H, W, 0);
   503	      auto noise = torch_randn(seed, nv);
   504	      Tensor nd = Tensor::from_host(noise.data(), {(int64_t)nv}, CCUDA_F32);
   505	      aug_k<<<nblk_of(nv), 256, 0, st()>>>(dst, nd.ptr<float>(), 0.999f, (float)(1.0 - 0.999), nv);
   506	      r0 += n;
   507	    }
   508	    // reference pictures: own frame grid (PackedLayout._frame_grid of their size) at t = L + i; every condition
   509	    // restarts the same noise stream (_cond_video_rows)
   510	    for (size_t i = 0; i < ref_images.size(); i++) {
   511	      const Tensor& z = ref_images[i];
   512	      const int rh = (int)z.dim(2), rw = (int)z.dim(3);
   513	      const double rarea = std::sqrt((double)rh * rw);
   514	      auto rhs = axis(rh, rarea), rws = axis(rw, rarea);
   515	      for (int y = 0; y < rh / 2; y++)
   516	        for (int x = 0; x < rw / 2; x++) {
   517	          size_t r = (size_t)L + r0 + (size_t)y * (rw / 2) + x;
   518	          pos[r * 3] = (double)L + (double)i, pos[r * 3 + 1] = rhs[y], pos[r * 3 + 2] = rws[x];
   519	        }
   520	      const int64_t n = (int64_t)(rh / 2) * (rw / 2);
   521	      float* dst = cond_rows.ptr<float>() + r0 * K;
   522	      size_t nv = (size_t)n * K;
   523	      patchify_k<<<nblk_of(nv), 256, 0, st()>>>(z.ptr<float>(), dst, m.video_c, 1, rh, rw, 0);
   524	      auto noise = torch_randn(seed, nv);
   525	      Tensor nd = Tensor::from_host(noise.data(), {(int64_t)nv}, CCUDA_F32);
   526	      aug_k<<<nblk_of(nv), 256, 0, st()>>>(dst, nd.ptr<float>(), 0.999f, (float)(1.0 - 0.999), nv);
   527	      r0 += n;
   528	    }
   529	    (void)n_kf;
   530	  }
   531	  double tg = cursor;
   532	  for (int t = 0; t < T; t++) {
   533	    for (int y = 0; y < hh; y++)
   534	      for (int x = 0; x < ww; x++) {
   535	        size_t r = (size_t)v0 + ((size_t)t * hh + y) * ww + x;
   536	        pos[r * 3] = tg, pos[r * 3 + 1] = hs[y], pos[r * 3 + 2] = ws[x];
   537	      }
   538	    tg += kFrameRescale * kFramePerToken[t % 5];
   539	  }
   540	  const int nf = (int)m.inv_freq_h.size();  // 16 per axis
   541	  const int half = 3 * nf;                  // 48 rotated pairs
   542	  std::vector<uint16_t> tab((size_t)seq * half * 4);
   543	  for (int64_t r = 0; r < seq; r++)
   544	    for (int a = 0; a < 3; a++)
   545	      for (int j = 0; j < nf; j++) {
   546	        float ang = (float)pos[r * 3 + a] * m.inv_freq_h[j];
   547	        float c = std::cos(ang), s = std::sin(ang);
   548	        uint16_t* e = &tab[((size_t)r * half + a * nf + j) * 4];
   549	        e[0] = f2bf(c), e[1] = f2bf(-s), e[2] = f2bf(s), e[3] = f2bf(c);
   550	      }
   551	  table = Tensor::from_host(tab.data(), {seq, half, 2, 2}, CCUDA_BF16);
   552	  if (half * 2 != m.rot) fail("MiniMax H3: unexpected rope width");
   553	  if (use_sla) fab = h3k::rope_fab(table.ptr<bf16>(), seq, m.rot);
   554	}
   555	
   556	Runner::Step Runner::prepare(float sigma, const float* x_video, const float* x_audio, float audio_scale) const {
   557	  Step S;
   558	  const int D = m.hidden;
   559	  // timesteps: model_base passes sigma * 1000, the model divides it back (F32 ops like ComfyUI)
   560	  const float sigma_v = std::max((sigma * 1000.f) / 1000.f, 1e-6f);
   561	  const float sigma_a = time_shift(sigma_v, shift_v, shift_a);
   562	  const float t_v = 1.f - sigma_v, t_a = 1.f - sigma_a;
   563	  const float t_c = std::max(t_v, 0.999f);  // VISUAL_COND_TIMESTEP: keyframe rows stay near clean
   564	  std::set<float> uniq{t_v, t_a};
   565	  if (n_cond) uniq.insert(t_c);
   566	  std::vector<float>& unique_t = S.unique_t;
   567	  unique_t.assign(uniq.begin(), uniq.end());
   568	  auto trow = [&](float t) { return (int)(std::find(unique_t.begin(), unique_t.end(), t) - unique_t.begin()); };
   569	  const int U = S.U = (int)unique_t.size();
   570	  S.sigma_a = sigma_a, S.sigma_v = sigma_v, S.row_v = trow(t_v), S.row_a = trow(t_a);
   571	  // per packed row: mod row index (t row * 3 + modality tag)
   572	  std::vector<int> modrow(seq);
   573	  for (int i = 0; i < L; i++) modrow[i] = trow(t_v) * 3 + tags[i];
   574	  for (int64_t r = L; r < a0; r++) modrow[r] = trow(t_c) * 3 + 0;
   575	  for (int64_t r = a0; r < v0; r++) modrow[r] = trow(t_a) * 3 + 2;
   576	  for (int64_t r = v0; r < seq; r++) modrow[r] = trow(t_v) * 3 + 0;
   577	  Tensor& modrow_d = S.modrow = Tensor::from_host(modrow.data(), {seq}, CCUDA_I32);
   578	  // time embedding and every block's modulation rows
   579	  Tensor tv = Tensor::from_host(unique_t.data(), {U}, CCUDA_F32);
   580	  Tensor temb = Tensor::empty({U, m.tdim}, CCUDA_F32);
   581	  t_emb_k<<<1, 256, 0, st()>>>(m.t_table.ptr<float>(), (int)m.t_table.dim(0), m.tdim, tv.ptr<float>(), U,
   582	                               temb.ptr<float>());
   583	  const int nblk = (int)m.blocks.size();
   584	  const int Nada = 18 * D;
   585	  Tensor& mod = S.mod = Tensor::empty({nblk, U, Nada}, CCUDA_BF16);
   586	  {
   587	    AdaPtrs p{};
   588	    for (int i = 0; i < nblk; i++) p.w[i] = m.blocks[i].ada_w.ptr<float>(), p.b[i] = m.blocks[i].ada_b.ptr<float>();
   589	    adaln_k<<<dim3(nblk_of((size_t)U * Nada), nblk), 256, 0, st()>>>(p, nblk, temb.ptr<float>(), U, m.tdim, Nada,
   590	                                                                    mod.ptr<bf16>());
   591	  }
   592	  Tensor& fmod = S.fmod = Tensor::empty({U, 2 * D}, CCUDA_F32);
   593	  linear_f32(U, 2 * D, m.tdim, temb.ptr<float>(), m.final_ada_w, m.final_ada_b, fmod.ptr<float>());
   594	
   595	  // embed and pack [text | audio | video]
   596	  Tensor& h = S.h = Tensor::empty({seq, D}, CCUDA_BF16);
   597	  CK(cudaMemcpyAsync(h.data(), ctx.data(), (size_t)L * D * 2, cudaMemcpyDeviceToDevice, st()));
   598	  const size_t na = (size_t)m.audio_c * 2 * A;
   599	  Tensor& xa = S.xa = Tensor::empty({(int64_t)na}, CCUDA_F32);
   600	  const float carry = __bfloat162float(__float2bfloat16_rn(sigma_a / sigma_v));
   601	  const bool carried = S.carried = audio_scale != 1.f;
   602	  if (na) carry_k<<<nblk_of(na), 256, 0, st()>>>(x_audio, xa.ptr<float>(), carried ? carry : 1.f, na);
   603	  {
   604	    if (!n_audio) goto video;
   605	    {
   606	    Tensor rows = Tensor::empty({n_audio, m.audio_c}, CCUDA_F32);
   607	    pack_audio_k<<<nblk_of(na), 256, 0, st()>>>(xa.ptr<float>(), rows.ptr<float>(), m.audio_c, A);
   608	    size_t tot = (size_t)n_audio * D;
   609	    embed_rows_k<<<nblk_of(tot), 256, 0, st()>>>(rows.ptr<float>(), m.audio_c, m.aproj_w.ptr<float>(),
   610	                                                m.aproj_b.ptr<float>(), D, h.ptr<bf16>() + (size_t)a0 * D, D, tot);
   611	    }
   612	  }
   613	video:
   614	  {
   615	    const int K = m.video_c * 4;
   616	    Tensor rows = Tensor::empty({n_video, K}, CCUDA_F32);
   617	    size_t nv = (size_t)n_video * K;
   618	    patchify_k<<<nblk_of(nv), 256, 0, st()>>>(x_video, rows.ptr<float>(), m.video_c, T, H, W);
   619	    size_t tot = (size_t)n_video * D;
   620	    embed_rows_k<<<nblk_of(tot), 256, 0, st()>>>(rows.ptr<float>(), K, m.vproj_w.ptr<float>(), m.vproj_b.ptr<float>(),
   621	                                                D, h.ptr<bf16>() + (size_t)v0 * D, D, tot);
   622	    if (n_cond) {
   623	      size_t tc = (size_t)n_cond * D;
   624	      embed_rows_k<<<nblk_of(tc), 256, 0, st()>>>(cond_rows.ptr<float>(), K, m.vproj_w.ptr<float>(),
   625	                                                 m.vproj_b.ptr<float>(), D, h.ptr<bf16>() + (size_t)L * D, D, tc);
   626	    }
   627	  }
   628	
   629	  return S;
   630	}
   631	
   632	void Runner::heads(const Step& S, const Tensor& h, float* out_video, float* out_audio, float audio_scale,
   633	                   Tensor* y_video, Tensor* y_audio) const {
   634	  const int D = m.hidden;
   635	  const Tensor& fmod = S.fmod;
   636	  const size_t na = (size_t)m.audio_c * 2 * A;
   637	  auto head = [&](int64_t r0, int64_t n, int row, const Tensor& w, const Tensor& bias, int C, Tensor& out, Tensor* keep) {
   638	    Tensor y = Tensor::empty({n, D}, CCUDA_F32);
   639	    const float* fm = fmod.ptr<float>() + (size_t)row * 2 * D;
   640	    final_mod_k<<<(unsigned)n, 256, 0, st()>>>(h.ptr<bf16>() + (size_t)r0 * D, m.final_norm.ptr<bf16>(), fm, fm + D, D,
   641	                                               m.final_eps, y.ptr<float>());
   642	    out = Tensor::empty({n, C}, CCUDA_F32);
   643	    linear_f32(n, C, D, y.ptr<float>(), w, bias, out.ptr<float>());
   644	    if (keep) *keep = y;
   645	  };
   646	  Tensor vrows, arows;
   647	  head(v0, n_video, S.row_v, m.vout_w, m.vout_b, m.video_c * 4, vrows, y_video);
   648	  size_t nvo = (size_t)m.video_c * T * H * W;
   649	  unpatchify_k<<<nblk_of(nvo), 256, 0, st()>>>(vrows.ptr<float>(), out_video, m.video_c, T, H, W);
   650	  if (n_audio) {
   651	    head(a0, n_audio, S.row_a, m.aout_w, m.aout_b, m.audio_c, arows, y_audio);
   652	    unpack_audio_k<<<nblk_of(na), 256, 0, st()>>>(arows.ptr<float>(), out_audio, m.audio_c, A);
   653	    if (S.carried) {
   654	      // d/d(sigma_v) of the carried variable: (1 - s) * x_carried + (1 + (s - 1) * sigma_a) * out
   655	      const float f = __bfloat162float(__float2bfloat16_rn(1.f + (audio_scale - 1.f) * S.sigma_a));
   656	      uncarry_k<<<nblk_of(na), 256, 0, st()>>>(S.xa.ptr<float>(), out_audio, 1.f - audio_scale, f, na);
   657	    }
   658	  }
   659	  CK(cudaGetLastError());
   660	}
   661	
   662	void Runner::forward(float sigma, const float* x_video, const float* x_audio, float* out_video, float* out_audio,
   663	                     float audio_scale) {
   664	  std::optional<prof::Scope> prof_fwd;  // H3_PROF_INNER=1: no outer scope, so the ops inside are recorded
   665	  if (prof::enabled() && !getenv("H3_PROF_INNER")) prof_fwd.emplace("h3 forward");
   666	  Step S = prepare(sigma, x_video, x_audio, audio_scale);
   667	  const int D = m.hidden;
   668	  const int nblk = (int)m.blocks.size(), U = S.U, Nada = 18 * D;
   669	  Tensor& h = S.h;
   670	  const Tensor& mod = S.mod;
   671	  const Tensor& modrow_d = S.modrow;
   672	  // blocks
   673	  const int64_t width = (int64_t)m.heads * m.head_dim;
   674	  Tensor hn = Tensor::empty({seq, D}, CCUDA_BF16), qkv = Tensor::empty({seq, 3 * width}, CCUDA_BF16);
   675	  Tensor o = Tensor::empty({seq, width}, CCUDA_BF16), a = Tensor::empty({seq, D}, CCUDA_BF16);
   676	  const size_t nx = (size_t)seq * D;
   677	  const int sink1 = (int)((v0 + 63) / 64), sinkq0 = (int)(a0 / 64);
   678	  bool cached = false;
   679	  if (fbc.on) {
   680	    if (!fbc.h0.defined()) {
   681	      fbc.h0 = Tensor::empty({seq, D}, CCUDA_BF16), fbc.res = Tensor::empty({seq, D}, CCUDA_BF16);
   682	      fbc.sums = Tensor::empty({2, seq}, CCUDA_F32);
   683	    }
   684	    CK(cudaMemcpyAsync(fbc.h0.data(), h.data(), nx * 2, cudaMemcpyDeviceToDevice, st()));
   685	  }
   686	  for (int i = 0; i < nblk; i++) {
   687	    const Block& b = m.blocks[i];
   688	    const bf16* md = mod.ptr<bf16>() + (size_t)i * U * Nada;
   689	    rms_mod(h.ptr<bf16>(), b.norm1, md, modrow_d.ptr<int>(), 0, 1, seq, D, m.eps, hn.ptr<bf16>());
   690	    lin(b.qkv, hn.ptr<bf16>(), seq, qkv.ptr<bf16>(), fp8);
   691	    if (use_sla) {
   692	      sla.run(i, qkv.ptr<bf16>(), seq, fab.ptr<float>(), m.rot, b.q_norm.ptr<bf16>(), b.k_norm.ptr<bf16>(), m.qk_eps,
   693	              0, sink1, sinkq0, sink1, o.ptr<bf16>(), st());
   694	    } else {
   695	      bf16* q = qkv.ptr<bf16>();
   696	      h3k::rms_rope(q, q + width, seq, m.heads, 3 * width, table.ptr<bf16>(), m.rot, b.q_norm.ptr<bf16>(),
   697	                    b.k_norm.ptr<bf16>(), m.qk_eps, st());
   698	      ops::attention<bf16>(q, q + width, q + 2 * width, o.ptr<bf16>(), 1, m.heads, m.head_dim, (int)seq, (int)seq,
   699	                           (int)(3 * width), (int)(3 * width), (int)(3 * width), (int)width, 0, 0, 0, 0,
   700	                           1.f / std::sqrt((float)m.head_dim), false);
   701	    }
   702	    lin(b.out, o.ptr<bf16>(), seq, a.ptr<bf16>(), fp8);
   703	    gate_res_k<<<nblk_of(nx), 256, 0, st()>>>(h.ptr<bf16>(), a.ptr<bf16>(), md, modrow_d.ptr<int>(), 2, D, nx);
   704	    rms_mod(h.ptr<bf16>(), b.norm2, md, modrow_d.ptr<int>(), 3, 4, seq, D, m.eps, hn.ptr<bf16>());
   705	    {
   706	      Tensor gu = Tensor::empty({seq, 2 * (int64_t)m.ffn}, CCUDA_BF16);
   707	      lin(b.fc1, hn.ptr<bf16>(), seq, gu.ptr<bf16>(), fp8);
   708	      lin_swiglu(b.fc2, gu.ptr<bf16>(), seq, a.ptr<bf16>(), fp8);
   709	    }
   710	    gate_res_k<<<nblk_of(nx), 256, 0, st()>>>(h.ptr<bf16>(), a.ptr<bf16>(), md, modrow_d.ptr<int>(), 5, D, nx);
   711	    if (i == 0 && fbc.on) {
   712	      sub_k<<<nblk_of(nx), 256, 0, st()>>>(h.ptr<bf16>(), fbc.h0.ptr<bf16>(), fbc.res.ptr<bf16>(), nx);
   713	      if (fbc.eligible && fbc.prev.defined() && fbc.tail.defined() && fbc.consecutive < fbc.max_hits &&
   714	          fbc_decide(D)) {
   715	        add_k<<<nblk_of(nx), 256, 0, st()>>>(h.ptr<bf16>(), fbc.tail.ptr<bf16>(), nx);
   716	        fbc.consecutive++, fbc.hits++;
   717	        cached = true;
   718	        break;
   719	      }
   720	      CK(cudaMemcpyAsync(fbc.h0.data(), h.data(), nx * 2, cudaMemcpyDeviceToDevice, st()));  // block 0's output
   721	    }
   722	  }
   723	  if (fbc.on && !cached) {
   724	    if (!fbc.tail.defined()) fbc.tail = Tensor::empty({seq, D}, CCUDA_BF16), fbc.prev = Tensor::empty({seq, D}, CCUDA_BF16);
   725	    sub_k<<<nblk_of(nx), 256, 0, st()>>>(h.ptr<bf16>(), fbc.h0.ptr<bf16>(), fbc.tail.ptr<bf16>(), nx);
   726	    std::swap(fbc.prev, fbc.res);
   727	    fbc.consecutive = 0, fbc.misses++;
   728	  }
   729	
   730	  heads(S, h, out_video, out_audio, audio_scale);
   731	}
   732	
   733	// Relative L1 change of block 0's residual against the last computed step's: max over the whole sequence, the audio
   734	// rows and each latent frame of the video (NoiraDEVIL's guards). Syncs the stream (a few hundred KB come back).
   735	bool Runner::fbc_decide(int D) {
   736	  fbc_rowsums_k<<<(unsigned)seq, 256, 0, st()>>>(fbc.res.ptr<bf16>(), fbc.prev.ptr<bf16>(), D, fbc.sums.ptr<float>(),
   737	                                                 fbc.sums.ptr<float>() + seq);
   738	  std::vector<float> hs((size_t)2 * seq);
   739	  CK(cudaMemcpyAsync(hs.data(), fbc.sums.data(), hs.size() * 4, cudaMemcpyDeviceToHost, st()));
   740	  CK(cudaStreamSynchronize(st()));
   741	  const float* d = hs.data();
   742	  const float* b = hs.data() + seq;
   743	  auto rel = [&](int64_t r0, int64_t r1) {
   744	    double sd = 0, sb = 0;
   745	    for (int64_t r = r0; r < r1; r++) sd += d[r], sb += b[r];
   746	    return sb > 0 ? sd / std::max(sb, 1e-8) : (sd > 0 ? 1e9 : 0.0);
   747	  };
   748	  double score = rel(0, seq);
   749	  if (n_audio > 0) score = std::max(score, rel(a0, a0 + n_audio));
   750	  if (fbc.temporal && T > 0 && n_video % T == 0) {
   751	    const int64_t per = n_video / T;
   752	    for (int t = 0; t < T; t++) score = std::max(score, rel(v0 + t * per, v0 + (t + 1) * per));
   753	  }
   754	  fbc.last_score = (float)score;
   755	  return std::isfinite(score) && score <= fbc.threshold;
   756	}
   757	
   758	namespace ops3 {
   759	void rms_mod(const bf16* x, const bf16* w, const bf16* mod, const int* modrow, int shift_c, int scale_c, int64_t rows,
   760	             int D, float eps, bf16* y) {
   761	  rms_mod_k<<<(unsigned)rows, 256, 0, st()>>>(x, w, mod, modrow, shift_c, scale_c, D, eps, y);
   762	}
   763	void gate_res(bf16* x, const bf16* a, const bf16* mod, const int* modrow, int gate_c, int D, size_t n) {
   764	  gate_res_k<<<nblk_of(n), 256, 0, st()>>>(x, a, mod, modrow, gate_c, D, n);
   765	}
   766	void add(bf16* x, const bf16* a, size_t n) { add_k<<<nblk_of(n), 256, 0, st()>>>(x, a, n); }
   767	void swiglu(const bf16* gu, bf16* y, int F, size_t n) { swiglu_k<<<nblk_of(n), 256, 0, st()>>>(gu, y, F, n); }
   768	void qk_norm(bf16* qkv, int64_t rows, int ld, int heads, const bf16* qw, const bf16* kw, float eps) {
   769	  qk_norm_k<<<dim3((unsigned)rows, 2 * heads), 32, 0, st()>>>(qkv, ld, heads, qw, kw, eps);
   770	}
   771	void linear(const Lin& l, const bf16* x, int64_t M, bf16* out) { lin(l, x, M, out); }
   772	}  // namespace ops3
   773	
   774	}  // namespace h3

exec
/bin/bash -lc 'nl -ba models/h3/lora.cu' in /mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src
exec
/bin/bash -lc "nl -ba dsh_gen.cu | sed -n '275,411p;430,630p'" in /mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src
exec
/bin/bash -lc 'nl -ba models/h3/sample.cu && ls models/h3' in /mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
     1	// LoRA merging for the MiniMax H3 DiT (see dit.h apply_loras). The VBVR-style LoRAs patch every projection of all
     2	// 50 blocks, so the weights are patched in place (a copy-on-write model would double 40 GB); a different LoRA set
     3	// first restores the patched projections from the checkpoint file.
     4	#include "dit.h"
     5	#include "upload.h"
     6	#include "../../gemm/gemm.h"
     7	#include "../../kernels/ops.h"
     8	#include <cuda_fp16.h>
     9	#include <map>
    10	#include <set>
    11	#include <tuple>
    12	
    13	namespace h3 {
    14	namespace {
    15	cudaStream_t st() { return compute_stream(); }
    16	std::string under(std::string s) {
    17	  for (auto& c : s)
    18	    if (c == '.') c = '_';
    19	  return s;
    20	}
    21	struct Pair {
    22	  std::string prefix, up, down;
    23	};
    24	bool find_pair(const STFile& f, const std::string& p, Pair& out) {
    25	  static const std::pair<const char*, const char*> forms[] = {
    26	      {".lora_up.weight", ".lora_down.weight"}, {".lora_B.weight", ".lora_A.weight"},
    27	      {".lora.up.weight", ".lora.down.weight"}, {".lora_B.default.weight", ".lora_A.default.weight"}};
    28	  for (auto& [u, d] : forms)
    29	    if (f.has(p + u) && f.has(p + d)) {
    30	      out = {p, p + u, p + d};
    31	      return true;
    32	    }
    33	  return false;
    34	}
    35	float scalar(const STTensor& t) {
    36	  switch (t.dtype) {
    37	    case CCUDA_F32: return *(const float*)t.data;
    38	    case CCUDA_F16: return h2f(*(const uint16_t*)t.data);
    39	    case CCUDA_BF16: return bf2f(*(const uint16_t*)t.data);
    40	    default: fail("LoRA alpha has an unsupported dtype");
    41	  }
    42	}
    43	__global__ void add_bf16_k(bf16* w, const float* d, size_t n) {
    44	  size_t i = blockIdx.x * (size_t)blockDim.x + threadIdx.x;
    45	  if (i < n) w[i] = __float2bfloat16_rn(__bfloat162float(w[i]) + d[i]);
    46	}
    47	inline unsigned nb(size_t n) { return (unsigned)((n + 255) / 256); }
    48	
    49	// Diffusers name of a projection (LakonLab pi-H3 adapters; lakonlab_loaders.minimax_h3_to_diffusers). swap: the
    50	// diffusers ff.net.0.proj holds the two SwiGLU halves of mlp.fc1 in the other order.
    51	std::string diffusers_name(const std::string& key, bool& swap) {
    52	  swap = false;
    53	  int i;
    54	  char tail[64];
    55	  if (sscanf(key.c_str(), "blocks.%d.%63s", &i, tail) != 2) return "";
    56	  std::string t = tail, b = "transformer_blocks." + std::to_string(i);
    57	  if (t == "attn.out_proj") return b + ".attn.to_out.0";
    58	  if (t == "mlp.fc1") return swap = true, b + ".ff.net.0.proj";
    59	  if (t == "mlp.fc2") return b + ".ff.net.2";
    60	  return "";
    61	}
    62	__global__ void swap_halves_k(const float* in, float* out, size_t half) {
    63	  size_t i = blockIdx.x * (size_t)blockDim.x + threadIdx.x;
    64	  if (i < 2 * half) out[i] = in[i < half ? i + half : i - half];
    65	}
    66	// Tensors a LakonLab adapter replaces whole ("set" patches): checkpoint key → (model tensor, adapter key).
    67	std::vector<std::tuple<std::string, Tensor*, std::string>> set_targets(Model& m) {
    68	  std::vector<std::tuple<std::string, Tensor*, std::string>> t;
    69	  for (size_t i = 0; i < m.blocks.size(); i++)
    70	    t.push_back({"blocks." + std::to_string(i) + ".adaln_proj.linear.weight", &m.blocks[i].ada_w,
    71	                 "transformer_blocks." + std::to_string(i) + ".adaln_proj.linear.weight"});
    72	  t.push_back({"final_layer.norm.weight", &m.final_norm, "norm_out.norm.weight"});
    73	  t.push_back({"final_layer.adaln_proj.linear.weight", &m.final_ada_w, "norm_out.linear.weight"});
    74	  t.push_back({"final_layer.adaln_proj.linear.bias", &m.final_ada_b, "norm_out.linear.bias"});
    75	  t.push_back({"final_layer.video_out.weight", &m.vout_w, "proj_out.weight"});
    76	  t.push_back({"final_layer.video_out.bias", &m.vout_b, "proj_out.bias"});
    77	  if (m.has_audio) {
    78	    t.push_back({"final_layer.audio_out.weight", &m.aout_w, "audio_proj_out.weight"});
    79	    t.push_back({"final_layer.audio_out.bias", &m.aout_b, "audio_proj_out.bias"});
    80	  }
    81	  return t;
    82	}
    83	// dst (its dtype and shape) ← st, converted on the GPU
    84	void set_tensor(Tensor& dst, const STTensor& st) {
    85	  if ((int64_t)st.nbytes / std::max<int64_t>(1, dtype_size(st.dtype)) != dst.numel())
    86	    fail("h3 adapter: tensor size mismatch");
    87	  Tensor src = Tensor::from_host(st.data, {dst.numel()}, st.dtype);
    88	  ops::convert(src.data(), src.dtype, dst.data(), dst.dtype, (size_t)dst.numel());
    89	}
    90	
    91	// Restores the projections and whole tensors in `keys` from the checkpoint.
    92	void restore(Model& m, const std::vector<std::string>& keys) {
    93	  if (keys.empty()) return;
    94	  std::set<std::string> want(keys.begin(), keys.end());
    95	  STFile f(m.path);
    96	  for (auto& [ck, t, ak] : set_targets(m))
    97	    if (want.count(ck)) set_tensor(*t, f.get(ck));
    98	  Uploader up(f);
    99	  std::vector<std::pair<Lin*, Tensor>> conv;
   100	  for (Lin* l : m.lins()) {
   101	    if (!want.count(l->key)) continue;
   102	    l->q8 = fp8::QWeight{};
   103	    const STTensor& w = f.get(l->key + ".weight");
   104	    if (w.dtype == l->w.dtype) up.add(w, l->w.data());
   105	    else conv.push_back({l, up.tensor(w)});
   106	    if (l->i8()) up.add(f.get(l->key + ".weight_scale"), l->scale.data());
   107	  }
   108	  up.run();
   109	  for (auto& [l, t] : conv) ops::convert(t.data(), t.dtype, l->w.data(), l->w.dtype, (size_t)t.numel());
   110	  CK(cudaStreamSynchronize(st()));
   111	}
   112	}  // namespace
   113	
   114	int apply_loras(Model& m, const std::vector<std::pair<std::string, float>>& want) {
   115	  if (m.applied == want) return 0;
   116	  double t0 = now_s();
   117	  restore(m, m.patched);
   118	  m.patched.clear();
   119	  m.applied.clear();
   120	  std::set<std::string> patched;
   121	  int count = 0;
   122	  for (auto& [path, strength] : want) {
   123	    if (strength == 0) continue;
   124	    STFile f(path);
   125	    std::set<std::string> used;
   126	    // LakonLab adapter (pi-H3): its non-LoRA tensors replace the model's (strength does not scale them)
   127	    for (auto& [ck, t, ak] : set_targets(m))
   128	      if (f.has(ak)) {
   129	        set_tensor(*t, f.get(ak));
   130	        patched.insert(ck);
   131	        used.insert(ak.substr(0, ak.rfind('.')));
   132	      }
   133	    for (Lin* l : m.lins()) {
   134	      Pair pr;
   135	      bool ok = false, swap = false;
   136	      const std::string dn = diffusers_name(l->key, swap);
   137	      for (auto& p : {"lora_unet_" + under(l->key), "diffusion_model." + l->key, "model.diffusion_model." + l->key,
   138	                      "transformer." + l->key, l->key})
   139	        if ((ok = find_pair(f, p, pr))) break;
   140	      if (ok) swap = false;
   141	      else if (!dn.empty()) ok = find_pair(f, dn, pr) || find_pair(f, "transformer." + dn, pr);
   142	      if (!ok) continue;
   143	      const STTensor& u = f.get(pr.up);
   144	      const STTensor& d = f.get(pr.down);
   145	      const int64_t O = u.shape[0], r = u.shape[1], I = d.shape[1];
   146	      if (O != l->N || I != l->K || d.shape[0] != r) {
   147	        fprintf(stderr, "h3 lora: shape mismatch for %s\n", l->key.c_str());
   148	        continue;
   149	      }
   150	      const float alpha = f.has(pr.prefix + ".alpha") ? scalar(f.get(pr.prefix + ".alpha")) : (float)r;
   151	      Tensor u32 = ops::to_dtype(Tensor::from_host(u.data, u.shape, u.dtype), CCUDA_F32);
   152	      Tensor d32 = ops::to_dtype(Tensor::from_host(d.data, d.shape, d.dtype), CCUDA_F32);
   153	      Tensor delta = Tensor::empty({O, I}, CCUDA_F32);
   154	      gemm::matmul((int)O, (int)I, (int)r, u32.data(), (int)r, d32.data(), (int)I, false, delta.data(), (int)I, CCUDA_F32,
   155	                   CCUDA_F32, strength * alpha / (float)r, st());
   156	      const size_t n = (size_t)O * I;
   157	      if (swap) {
   158	        Tensor sw = Tensor::empty({O, I}, CCUDA_F32);
   159	        swap_halves_k<<<nb(n), 256, 0, st()>>>(delta.ptr<float>(), sw.ptr<float>(), n / 2);
   160	        delta = sw;
   161	      }
   162	      if (l->i8()) {
   163	        Tensor w = Tensor::empty({O, I}, CCUDA_BF16);
   164	        h3k::dequantize_int8_convrot(l->w.ptr<int8_t>(), l->scale.ptr<float>(), O, I, w.ptr<bf16>(), st());
   165	        add_bf16_k<<<nb(n), 256, 0, st()>>>(w.ptr<bf16>(), delta.ptr<float>(), n);
   166	        h3k::quantize_int8_convrot_weight(w.ptr<bf16>(), O, I, l->w.ptr<int8_t>(), l->scale.ptr<float>(), st());
   167	      } else {
   168	        add_bf16_k<<<nb(n), 256, 0, st()>>>(l->w.ptr<bf16>(), delta.ptr<float>(), n);
   169	      }
   170	      l->q8 = fp8::QWeight{};
   171	      patched.insert(l->key);
   172	      used.insert(pr.prefix);
   173	      count++;
   174	    }
   175	    size_t unused = 0;
   176	    for (auto& kv : f.tensors) {
   177	      bool hit = false;
   178	      for (auto& p : used)
   179	        if (kv.first.compare(0, p.size(), p) == 0 && kv.first.size() > p.size() && kv.first[p.size()] == '.') hit = true;
   180	      unused += !hit;
   181	    }
   182	    fprintf(stderr, "h3 lora %s: %zu modules applied, %zu keys not loaded\n", path.c_str(), used.size(), unused);
   183	    m.applied.push_back({path, strength});
   184	  }
   185	  m.patched.assign(patched.begin(), patched.end());
   186	  CK(cudaStreamSynchronize(st()));
   187	  fprintf(stderr, "h3 lora: %d projections patched in %.1f s\n", count, now_s() - t0);
   188	  return count;
   189	}
   190	
   191	}  // namespace h3

 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
   275	  const int h = H / 8, w = W / 8;
   276	
   277	  double t0 = now_s();
   278	  auto encode = [&](const std::string& text) {
   279	    auto tk = anima_tokenize(text);
   280	    return dit->crossattn(te->encode(tk.qwen), tk.t5, tk.t5_weights);
   281	  };
   282	  Tensor cp = encode(job.str("prompt"));
   283	  const bool use_u = cfg != 1.0;
   284	  Tensor cn = use_u ? encode(job.str("negative", "worst quality, low quality, blurry")) : Tensor();
   285	  double t_te = now_s() - t0;
   286	
   287	  DiscreteSchedule ms;
   288	  ms.init_flow(3.0f, 1.0f);  // supported_models.Anima
   289	  auto sig = ksampler_sigmas(ms, sampler, scheduler, steps, 1.0);
   290	  // empty latent → (x - mean) / std = -mean / std, then noise (torch.randn [B, 16, 1, h, w] order)
   291	  const size_t per = (size_t)h * w * 16, n = per * B;
   292	  std::vector<float> xi(n);
   293	  auto nz = torch_randn(seed, n);
   294	  const float s0 = sig[0];
   295	  for (int b = 0; b < B; b++)
   296	    for (int c = 0; c < 16; c++)
   297	      for (int p = 0; p < h * w; p++) {
   298	        size_t d = (size_t)b * per + (size_t)p * 16 + c;
   299	        float x0 = -kWan21Mean[c] / kWan21Std[c];
   300	        xi[d] = s0 * nz[(size_t)b * per + (size_t)c * h * w + p] + (1.f - s0) * x0;
   301	      }
   302	  Tensor x = Tensor::from_host(xi.data(), {B, h, w, 16}, CCUDA_F32);
   303	
   304	  auto stack = [&](const Tensor& c, const Tensor* c2) {
   305	    int64_t S = c.dim(1);
   306	    int rows = c2 ? 2 * B : B;
   307	    Tensor o = Tensor::empty({rows, S, 1024}, CCUDA_BF16);
   308	    size_t off = 0;
   309	    for (int r = 0; r < rows; r++) {
   310	      const Tensor& src = r < B ? c : *c2;
   311	      CK(cudaMemcpyAsync((char*)o.data() + off, src.data(), src.nbytes(), cudaMemcpyDeviceToDevice, st()));
   312	      off += src.nbytes();
   313	    }
   314	    return o;
   315	  };
   316	  const bool batched = !use_u || cp.dim(1) == cn.dim(1);
   317	  AnimaDiT::Context c_all, c_pos, c_neg;
   318	  if (batched) c_all = dit->prepare_context(use_u ? stack(cp, &cn) : stack(cp, nullptr));
   319	  else c_pos = dit->prepare_context(stack(cp, nullptr)), c_neg = dit->prepare_context(stack(cn, nullptr));
   320	  const int NB = use_u ? 2 * B : B;
   321	  Denoiser model = [&](const Tensor& xs, float sigma) {
   322	    size_t cnt = xs.numel();
   323	    float t = ms.timestep(sigma);
   324	    Tensor v;
   325	    if (batched) {
   326	      Tensor xin = Tensor::empty({NB, h, w, 16}, CCUDA_BF16);
   327	      to_bf16_rep_k<<<nb(cnt * (use_u ? 2 : 1)), 256, 0, st()>>>(xs.ptr<float>(), xin.ptr<bf16>(), cnt, use_u ? 2 : 1);
   328	      v = dit->forward(xin, std::vector<float>(NB, t), c_all);
   329	    } else {
   330	      Tensor xin = Tensor::empty({B, h, w, 16}, CCUDA_BF16);
   331	      to_bf16_rep_k<<<nb(cnt), 256, 0, st()>>>(xs.ptr<float>(), xin.ptr<bf16>(), cnt, 1);
   332	      Tensor vc = dit->forward(xin, std::vector<float>(B, t), c_pos), vu = dit->forward(xin, std::vector<float>(B, t), c_neg);
   333	      v = Tensor::empty({2 * B, h, w, 16}, CCUDA_BF16);
   334	      CK(cudaMemcpyAsync(v.data(), vc.data(), vc.nbytes(), cudaMemcpyDeviceToDevice, st()));
   335	      CK(cudaMemcpyAsync((char*)v.data() + vc.nbytes(), vu.data(), vu.nbytes(), cudaMemcpyDeviceToDevice, st()));
   336	    }
   337	    if ((size_t)v.numel() != cnt * (use_u ? 2 : 1)) fail("Anima: velocity shape mismatch");
   338	    Tensor den = Tensor::empty(xs.shape, CCUDA_F32);
   339	    anima_cfg_k<<<nb(cnt), 256, 0, st()>>>(xs.ptr<float>(), v.ptr<bf16>(), den.ptr<float>(), sigma, (float)cfg, cnt,
   340	                                            use_u ? 1 : 0);
   341	    return den;
   342	  };
   343	  double t1 = now_s();
   344	  Tensor out = sample(sampler, model, x, sig, seed, nullptr, &ms);
   345	  CK(cudaStreamSynchronize(st()));
   346	  double t_sample = now_s() - t1;
   347	  // inverse_noise_scaling, process_out
   348	  auto ho = out.to_host();
   349	  float* fo = (float*)ho.data();
   350	  const float inv = 1.f / (1.f - sig.back());
   351	  for (size_t i = 0; i < n; i++) fo[i] = fo[i] * inv * kWan21Std[i % 16] + kWan21Mean[i % 16];
   352	  double t2 = now_s();
   353	  Tensor img = vae->decode(Tensor::from_host(fo, out.shape, CCUDA_F32));
   354	  auto files = media::save_png(img, out_prefix(job, "img"));
   355	  JVal r = jobj({{"te_s", jnum(t_te)}, {"sample_s", jnum(t_sample)}, {"decode_s", jnum(now_s() - t2)}});
   356	  JVal outs = jarr({});
   357	  for (auto& f : files) outs.a.push_back(jstr(f));
   358	  return jobj({{"outputs", outs}, {"timing", r}});
   359	}
   360	
   361	// ------------------------------------------------------------------ MiniMax H3 / P-H3 shared
   362	constexpr const char* kH3Unet = "10Eros_Max_h3_8stepTURBO_beta7.safetensors";
   363	constexpr const char* kH3Te = "qwen3vl_32b_minimax_h3_int8_convrot.safetensors";
   364	constexpr const char* kH3VaeV = "minimax_h3_video_vae_fp16.safetensors";
   365	constexpr const char* kH3VaeA = "minimax_h3_audio_vae_fp32.safetensors";
   366	constexpr const char* kH3Lora = "h3/external/H3_VBVR_Pro-V2.safetensors";
   367	// pi-H3 1.5 (LakonLab, pi-Flow v2 distillation of MiniMax H3 FL2VA): 2- or 4-step adapters on the official base
   368	constexpr const char* kPiH3Base = "minimax_h3_fl2va_pruned_int8_convrot.safetensors";
   369	constexpr const char* kPiH3Adapter2 = "h3/external/pi_h3_1_5_2step_adapter.safetensors";
   370	constexpr const char* kPiH3Adapter4 = "h3/external/pi_h3_1_5_4step_adapter.safetensors";
   371	
   372	// pi-Flow scheduler (ComfyUI-piFlow piflow_scheduler.py): raw t from max_raw_t down to a final step scaled by
   373	// final_step_size_scale, mapped through the model's time shift; then 0.
   374	std::vector<float> piflow_sigmas(int steps, float shift, float max_raw_t = 1.f, float min_raw_t = 0.f,
   375	                                 float final_scale = 0.5f) {
   376	  std::vector<float> s;
   377	  const float last = (max_raw_t - min_raw_t) * final_scale / (steps - 1 + final_scale) + min_raw_t;
   378	  for (int i = 0; i < steps; i++) {
   379	    const float t = steps == 1 ? max_raw_t : max_raw_t + (last - max_raw_t) * i / (steps - 1);
   380	    s.push_back(t >= 1.f ? 1.f : t <= 0.f ? 0.f : shift * t / (1.f + (shift - 1.f) * t));  // percent_to_sigma(1 - t)
   381	  }
   382	  s.push_back(0.f);
   383	  return s;
   384	}
   385	// The video VAE that decodes: a seamless-anime decoder placed under models/vae wins over the stock one.
   386	std::string h3_decode_vae(const Job& job) {
   387	  std::string name = job.str("video_vae");
   388	  if (!name.empty()) return Job::model_file("vae", name);
   389	  for (auto& f : paths().list_models("vae")) {
   390	    std::string l = f;
   391	    std::transform(l.begin(), l.end(), l.begin(), ::tolower);
   392	    if (l.find("h3") != std::string::npos && l.find("seamless") != std::string::npos) return Job::model_file("vae", f);
   393	  }
   394	  return Job::model_file("vae", kH3VaeV);
   395	}
   396	constexpr const char* kPh3Unet = "p-h3-image_int8_convrot.safetensors";
   397	constexpr const char* kPh3Te = "p-h3-image_text_encoder_int8_convrot.safetensors";
   398	constexpr const char* kPh3Vae = "p-h3-image_vae_int8_convrot.safetensors";
   399	const std::vector<float> kPh3Sigmas = {1.0f, 0.984753f, 0.967905f, 0.951688f, 0.925372f, 0.881923f, 0.810083f, 0.528718f, 0.0f};
   400	constexpr int kFps = 24, kAudioFps = 40;
   401	
   402	std::shared_ptr<h3::Model> h3_dit(const std::string& p) {
   403	  return resident<h3::Model>("h3-dit:" + p, file_size(p), [&] {
   404	    STFile f(p);
   405	    return h3::Model::load(f);
   406	  });
   407	}
   408	// The single-frame 3D-CNN encoder of a VAE file (H3 video VAE or P-H3 VAE): keyframes, references, edit inputs.
   409	std::shared_ptr<ph3::Vae> ph3_vae(const std::string& p, bool decoder = true) {
   410	  return resident<ph3::Vae>(std::string(decoder ? "ph3-vae:" : "vae-enc:") + p, decoder ? file_size(p) : (1ull << 30), [&] {
   411	    STFile f(p);
   430	  while (frames % 17 != 5) frames++;
   431	  latent_t = frames <= 5 ? 2 : ((frames - 5) / 17) * 5 + 2;
   432	  audio_t = (int)std::nearbyint((double)frames / kFps * kAudioFps);
   433	}
   434	
   435	// ------------------------------------------------------------------ MiniMax H3 video (t2v / i2v / ref)
   436	JVal run_h3(const Job& job) {
   437	  const std::string mode = job.str("mode", "t2v");
   438	  if (mode != "t2v" && mode != "i2v" && mode != "ref") fail("video mode must be t2v, i2v or ref");
   439	  // engine "full" (default): the official FL2VA base at its full 50-step euler schedule, sped up without removing
   440	  // steps (NoiraDEVIL's recipe: first-block residual cache, 15 % sparse attention with dense early / late steps);
   441	  // "pi": pi-H3 1.5, 2 or 4 steps on the same base; "turbo": the 10Eros 8-step checkpoint
   442	  const std::string engine = job.str("engine", "full");
   443	  if (engine != "pi" && engine != "turbo" && engine != "full") fail("h3 engine must be full, pi or turbo");
   444	  const bool pi = engine == "pi", full = engine == "full";
   445	  int W, H;
   446	  job.size(W, H, 640, 384);
   447	  if (W < 64 || H < 64 || W % 32 || H % 32 || W > 2048 || H > 2048) fail("H3 size must be multiples of 32 in 64..2048");
   448	  const int length = (int)job.num("length", 39), steps = (int)job.num("steps", pi ? 2 : full ? 50 : 8);
   449	  if (steps < 1 || steps > 100) fail("steps must be 1..100");
   450	  if (pi && steps != 2 && steps != 4) fail("pi-H3 runs 2 or 4 steps");
   451	  const uint64_t seed = (uint64_t)job.num("seed", 42);
   452	  int frames, LT, AT;
   453	  temporal_shape(length, frames, LT, AT);
   454	
   455	  const std::string dp = Job::model_file("diffusion_models", pi || full ? kPiH3Base : kH3Unet);
   456	  const std::string tp = Job::model_file("text_encoders", kH3Te);
   457	  const std::string vvp = Job::model_file("vae", kH3VaeV), avp = Job::model_file("vae", kH3VaeA);
   458	  const std::string dvp = h3_decode_vae(job);
   459	
   460	  // ---- conditioning pictures: i2v keyframes or ref pictures (Qwen sees them as <Picture i>)
   461	  std::vector<Tensor> pictures;
   462	  std::vector<h3::Keyframe> keyframes;
   463	  std::vector<Tensor> refs;
   464	  uint64_t pic_hash = 0;
   465	  double t0 = now_s();
   466	  if (mode == "i2v") {
   467	    std::string ff = job.str("first_frame"), lf = job.str("last_frame");
   468	    if (ff.empty() && lf.empty()) fail("i2v needs first_frame or last_frame");
   469	    Tensor fi = ff.empty() ? Tensor() : media::load_image(ff), li = lf.empty() ? Tensor() : media::load_image(lf);
   470	    std::vector<float> fh = fi.defined() ? host_rgb(fi) : std::vector<float>(), lh = li.defined() ? host_rgb(li) : std::vector<float>();
   471	    h3::Pictures pics = h3::i2v_pictures(fi.defined() ? fh.data() : nullptr, fi.defined() ? (int)fi.dim(1) : 0,
   472	                                         fi.defined() ? (int)fi.dim(2) : 0, 3, li.defined() ? lh.data() : nullptr,
   473	                                         li.defined() ? (int)li.dim(1) : 0, li.defined() ? (int)li.dim(2) : 0, 3, W, H, frames);
   474	    auto enc = ph3_vae(vvp, false);
   475	    for (size_t i = 0; i < pics.images.size(); i++)
   476	      keyframes.push_back({encode_latent(*enc, pics.images[i], false), pics.anchor[i]});
   477	    pictures = pics.images;
   478	    pic_hash = pics.hash;
   479	  } else if (mode == "ref") {
   480	    auto names = job.list("ref_images");
   481	    if (names.empty()) fail("ref needs ref_images");
   482	    if (names.size() > 9) fail("at most 9 ref_images");
   483	    auto enc = ph3_vae(vvp, false);
   484	    for (auto& n : names) {
   485	      Tensor im = media::load_image(n);
   486	      const int h0 = (int)im.dim(1), w0 = (int)im.dim(2);
   487	      auto sz = within_area(w0, h0, (double)W * H, 32, false);  // ref_image_size "match": down only, to the canvas area (CANVAS_MULTIPLE 32)
   488	      Tensor r = resize(host_rgb(im), h0, w0, sz.first, sz.second);
   489	      pictures.push_back(r);
   490	      refs.push_back(encode_latent(*enc, r, false));
   491	      auto px = r.to_host();
   492	      pic_hash = pic_hash * 1099511628211ull + (uint64_t)sz.first * 131 + sz.second;
   493	      for (size_t q = 0; q < px.size(); q++) pic_hash = (pic_hash ^ px[q]) * 1099511628211ull;
   494	    }
   495	  }
   496	  const double t_pics = now_s() - t0;
   497	
   498	  // ---- text (cached per prompt + pictures; the 25 GB encoder stays resident while VRAM allows)
   499	  const std::string prompt = job.str("prompt");
   500	  const std::string tkey = tp + "\n" + mode + "\n" + prompt + "\n" + std::to_string(pictures.size()) + ":" + std::to_string(pic_hash);
   501	  h3::TextCond tc;
   502	  double t1 = now_s();
   503	  if (auto it = g_h3_text.find(tkey); it != g_h3_text.end()) tc = it->second;
   504	  else {
   505	    auto te = resident<h3::TextEncoder>("h3-te:" + tp, file_size(tp), [&] { return std::make_shared<h3::TextEncoder>(tp); });
   506	    tc = te->encode(prompt, pictures, "<Picture %d>: ");
   507	    if (g_h3_text.size() > 32) g_h3_text.clear();
   508	    g_h3_text[tkey] = tc;
   509	    // the DiT (40 GB) + activations must fit next to it: evict other models first (the encoder is still pinned),
   510	    // and give the encoder's VRAM back only if that is not enough
   511	    if (!g_res.count("h3-dit:" + dp)) {
   512	      make_room(file_size(dp) + (12ull << 30));
   513	      if (free_vram() < file_size(dp) + (12ull << 30)) drop("h3-te:" + tp);
   514	    }
   515	    g_pin.erase("h3-te:" + tp);
   516	  }
   517	  const double t_te = now_s() - t1;
   518	
   519	  // ---- DiT with the default VBVR LoRA plus the job's
   520	  auto dit = h3_dit(dp);
   521	  std::vector<std::pair<std::string, float>> lo;
   522	  if (pi) lo.push_back({Job::model_file("loras", steps == 2 ? kPiH3Adapter2 : kPiH3Adapter4), 1.f});
   523	  if (job.num("vbvr", 1) != 0) lo.push_back({Job::model_file("loras", kH3Lora), 1.f});
   524	  for (auto& l : job.loras("h3")) lo.push_back(l);
   525	  if (lo.size() > 5) lo.resize(5);
   526	  double t2 = now_s();
   527	  try {
   528	    h3::apply_loras(*dit, lo);
   529	  } catch (...) {
   530	    dit.reset();
   531	    drop("h3-dit:" + dp);
   532	    throw;
   533	  }
   534	  const double t_lora = now_s() - t2;
   535	
   536	  h3::SampleOpts o;
   537	  DiscreteSchedule ms;
   538	  o.shift_v = (float)job.num("shift_video", pi || full ? 12.0 : 10.0), o.shift_a = (float)job.num("shift_audio", 3.0);
   539	  if (full) {
   540	    ms.init_flow(o.shift_v, 1000.f);
   541	    o.sigmas = calculate_sigmas(ms, "simple", steps);
   542	    o.sampler = job.str("sampler", "euler");
   543	  } else if (pi) {
   544	    o.sigmas = piflow_sigmas(steps, o.shift_v);
   545	    o.sampler = "euler";
   546	  } else {
   547	    ms.init_flow(o.shift_v, 1000.f);
   548	    o.sigmas = calculate_sigmas(ms, "simple", steps);
   549	    o.sampler = job.str("sampler", "res_multistep");
   550	  }
   551	  o.seed = seed;
   552	  // two steps leave room for dense attention (pi-H3 is closest to its teacher with it); turbo stays sparse (SLA)
   553	  // Attention: turbo stays sparse (SLA). pi-H3: small videos run dense; large ones (> 12k video tokens) run the first
   554	  // step dense and the rest sparse (NoiraDEVIL's dense-early schedule). 1344x768x121 at 2 steps: dense 17.3 s,
   555	  // dense-first 12.4 s (25.5 dB PSNR vs dense), all-sparse 6.8 s (18.7 dB) — measured 2026-12-05.
   556	  const int64_t vtokens = (int64_t)(W / 32) * (H / 32) * LT;
   557	  const bool big = vtokens > 12000;
   558	  o.sla = job.num("sparse", pi ? (big ? 1 : 0) : 1) != 0;
   559	  o.sla_keep = job.num("sla_keep_percent", full ? 15.0 : 10.0) / 100.0;
   560	  // full: dense attention on the first and last 6 % of the schedule (3 + 3 of 50 steps)
   561	  const int edge = full ? std::max(1, (steps * 6 + 99) / 100) : 0;
   562	  o.dense_first = (int)job.num("dense_first", pi && big ? 1 : edge), o.dense_last = (int)job.num("dense_last", edge);
   563	  // full, large videos: the edge steps run sparse at 40 % instead of dense (1344x768x121: 102 s -> 78 s sampling,
   564	  // 25.2 dB PSNR against dense edges, same composition; 2026-12-05). Small videos keep dense edges (cheap there).
   565	  o.edge_keep = job.num("edge_keep_percent", full && big ? 40.0 : 0.0) / 100.0;
   566	  o.fbc = job.num("block_cache", full ? 1 : 0) != 0;
   567	  o.fbc_threshold = (float)job.num("block_cache_threshold", 0.15);
   568	  o.fbc_max_hits = (int)job.num("block_cache_max_hits", 4);
   569	  o.fp8 = job.str("dtype").rfind("fp8", 0) == 0;
   570	  o.keyframes = keyframes;
   571	  o.ref_images = refs;
   572	  const int LH = H / 16, LW = W / 16;
   573	  Tensor video = Tensor::zeros({24, LT, LH, LW}, CCUDA_F32), audio = Tensor::zeros({32, 2, AT}, CCUDA_F32);
   574	  double t3 = now_s();
   575	  h3::sample(*dit, tc, nullptr, video, audio, LT, LH, LW, AT, o);
   576	  CK(cudaStreamSynchronize(st()));
   577	  const double t_sample = now_s() - t3;
   578	
   579	  // ---- decode
   580	  double t4 = now_s();
   581	  auto vvae = resident<h3::VideoVAE>("h3-vvae:" + dvp, file_size(dvp), [&] {
   582	    STFile f(dvp);
   583	    if (!h3::VideoVAE::detect(f)) fail("not a MiniMax H3 video VAE: " + dvp);
   584	    return std::make_shared<h3::VideoVAE>(f);
   585	  });
   586	  Tensor img = vvae->decode(video, LT, LH, LW);
   587	  auto avae = resident<h3::AudioVAE>("h3-avae:" + avp, file_size(avp), [&] {
   588	    STFile f(avp);
   589	    return std::make_shared<h3::AudioVAE>(f);
   590	  });
   591	  auto wave = avae->decode(audio, AT);
   592	  h3::AudioVAE::normalize_loudness(wave);
   593	  auto host = img.to_host();
   594	  const double t_dec = now_s() - t4;
   595	  std::string out = out_prefix(job, "vid") + ".mp4";
   596	  media::write_mp4(out, (const float*)host.data(), (int)img.dim(0), (int)img.dim(1), (int)img.dim(2), kFps, &wave,
   597	                   h3::AudioVAE::kSampleRate);
   598	  JVal r = jobj({{"pictures_s", jnum(t_pics)}, {"te_s", jnum(t_te)}, {"lora_s", jnum(t_lora)}, {"sample_s", jnum(t_sample)},
   599	                 {"decode_s", jnum(t_dec)}});
   600	  return jobj({{"outputs", jarr({jstr(out)})}, {"timing", r}, {"engine", jstr(engine)}, {"steps", jnum(steps)},
   601	               {"video_vae", jstr(fs::path(dvp).filename().string())}});
   602	}
   603	
   604	// ------------------------------------------------------------------ P-H3 image / edit
   605	constexpr int kPh3Default = 2912;  // PH3_IMAGE_SIZE
   606	
   607	JVal run_ph3(const Job& job, bool edit) {
   608	  const std::string dp = Job::model_file("diffusion_models", kPh3Unet), tp = Job::model_file("text_encoders", kPh3Te);
   609	  const std::string vp = Job::model_file("vae", kPh3Vae);
   610	  int width = 0, height = 0;
   611	  if (!edit) job.size(width, height, 1024, 1024);
   612	  const uint64_t seed = (uint64_t)job.num("seed", 42);
   613	
   614	  // edit inputs: ImageScaleToTotalPixels (lanczos, 4 MP, steps of 32), then the vision copy (1 MP) and the latent copy
   615	  std::vector<Tensor> vision, refs;
   616	  std::vector<std::pair<int, int>> sizes;
   617	  double t0 = now_s();
   618	  std::shared_ptr<ph3::Vae> vae = ph3_vae(vp);
   619	  if (edit) {
   620	    auto names = job.list("images");
   621	    if (names.empty()) fail("edit needs images");
   622	    if (names.size() > 8) names.resize(8);
   623	    const double area = (double)kPh3Default * kPh3Default;
   624	    for (auto& n : names) {
   625	      Tensor im = media::load_image(n);
   626	      const int h0 = (int)im.dim(1), w0 = (int)im.dim(2);
   627	      auto rgb = host_rgb(im);
   628	      auto s4 = within_area(w0, h0, 4.0 * 1024 * 1024, 32, true);
   629	      Tensor scaled = resize(rgb, h0, w0, s4.first, s4.second);
   630	      auto srgb = host_rgb(scaled);

 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
     1	// MiniMax H3 sampling (see sample.h).
     2	#include "sample.h"
     3	#include "../../sampling/sampling.h"
     4	#include <cmath>
     5	#include <random>
     6	
     7	namespace h3 {
     8	namespace {
     9	cudaStream_t st() { return compute_stream(); }
    10	// ---- sampling ----
    11	__global__ void noise_scale_k(float* x, const float* noise, const float* lat, float sigma, float lat_scale, size_t n) {
    12	  size_t i = blockIdx.x * (size_t)blockDim.x + threadIdx.x;
    13	  if (i < n) x[i] = sigma * noise[i] + (1.f - sigma) * lat[i] * lat_scale;
    14	}
    15	// den = x - sigma * (u + cfg (c - u)) with c, u the model outputs (u null: no CFG)
    16	__global__ void cfg_k(const float* x, const float* c, const float* u, float* den, float sigma, float cfg, size_t n) {
    17	  size_t i = blockIdx.x * (size_t)blockDim.x + threadIdx.x;
    18	  if (i >= n) return;
    19	  float out = u ? u[i] + cfg * (c[i] - u[i]) : c[i];
    20	  den[i] = x[i] - out * sigma;
    21	}
    22	__global__ void scale_k(const float* x, float* y, float s, size_t n) {
    23	  size_t i = blockIdx.x * (size_t)blockDim.x + threadIdx.x;
    24	  if (i < n) y[i] = x[i] * s;
    25	}
    26	inline unsigned nb(size_t n) { return (unsigned)((n + 255) / 256); }
    27	
    28	// Two torch.randn draws from one generator (prepare_noise on the nested latent: video, then audio).
    29	std::vector<float> torch_randn_pair(uint64_t seed, size_t n1, size_t n2) {
    30	  std::mt19937 gen((uint32_t)(seed & 0xffffffffu));
    31	  auto uniform = [&] { return (float)((double)(gen() & 0xFFFFFF) * (1.0 / 16777216.0)); };
    32	  auto fill16 = [](float* p) {
    33	    for (int j = 0; j < 8; j++) {
    34	      float u1 = 1 - p[j], u2 = p[j + 8];
    35	      float radius = std::sqrt(-2 * std::log(u1));
    36	      float theta = (float)(2.0 * M_PI * u2);
    37	      p[j] = radius * std::cos(theta);
    38	      p[j + 8] = radius * std::sin(theta);
    39	    }
    40	  };
    41	  std::vector<float> out(n1 + n2);
    42	  for (int part = 0; part < 2; part++) {
    43	    size_t n = part ? n2 : n1;
    44	    float* d = out.data() + (part ? n1 : 0);
    45	    if (n < 16) fail("H3 noise: latent too small");
    46	    for (size_t i = 0; i < n; i++) d[i] = uniform();
    47	    for (size_t i = 0; i + 16 <= n; i += 16) fill16(&d[i]);
    48	    if (n % 16) {
    49	      float* p = &d[n - 16];
    50	      for (int i = 0; i < 16; i++) p[i] = uniform();
    51	      fill16(p);
    52	    }
    53	  }
    54	  return out;
    55	}
    56	
    57	}  // namespace
    58	
    59	void sample(const Model& dit, const TextCond& pos, const TextCond* neg, Tensor& video, Tensor& audio, int T, int H, int W,
    60	            int A, const SampleOpts& o) {
    61	  const size_t nv = (size_t)24 * T * H * W, na = (size_t)32 * 2 * A, n = nv + na;
    62	  const float scale = o.shift_v / o.shift_a;  // ModelSamplingAV.audio_scale
    63	  std::vector<float> s = o.sigmas;
    64	  if (s.size() < 2) fail("SamplerCustomAdvanced: need at least one step");
    65	  // the packed flow latent [video | audio * audio_scale]
    66	  Tensor lat_flat = Tensor::empty({(int64_t)n}, CCUDA_F32);
    67	  CK(cudaMemcpyAsync(lat_flat.data(), video.data(), nv * 4, cudaMemcpyDeviceToDevice, st()));
    68	  scale_k<<<nb(na), 256, 0, st()>>>(audio.ptr<float>(), lat_flat.ptr<float>() + nv, scale, na);
    69	  Tensor x = Tensor::empty({(int64_t)n}, CCUDA_F32);
    70	  if (!o.add_noise) {
    71	    CK(cudaMemcpyAsync(x.data(), lat_flat.data(), n * 4, cudaMemcpyDeviceToDevice, st()));
    72	  } else {
    73	    auto nz = torch_randn_pair(o.seed, nv, na);
    74	    Tensor nd = Tensor::from_host(nz.data(), {(int64_t)n}, CCUDA_F32);
    75	    noise_scale_k<<<nb(n), 256, 0, st()>>>(x.ptr<float>(), nd.ptr<float>(), lat_flat.ptr<float>(), s[0], 1.f, n);
    76	  }
    77	  // conditioning: refined text once per sampling, one runner (layout, SLA statistics) per branch
    78	  const bool use_neg = neg && o.cfg != 1.0;
    79	  auto runner = [&](const TextCond& c) {
    80	    Tensor ctxr = dit.refine_text(c.text);
    81	    const bool positive = &c == &pos;
    82	    return std::make_shared<Runner>(dit, ctxr, c.tags, T, H, W, A, o.shift_v, o.shift_a, o.sla, o.sla_keep,
    83	                                    positive ? o.keyframes : std::vector<Keyframe>{}, o.seed,
    84	                                    positive ? o.ref_images : std::vector<Tensor>{});
    85	  };
    86	  auto rp = runner(pos);
    87	  rp->fp8 = o.fp8;
    88	  std::shared_ptr<Runner> rn = use_neg ? runner(*neg) : nullptr;
    89	  if (rn) rn->fp8 = o.fp8;
    90	  for (Runner* r : {rp.get(), rn.get()})
    91	    if (r) r->fbc.on = o.fbc, r->fbc.threshold = o.fbc_threshold, r->fbc.max_hits = o.fbc_max_hits;
    92	  Tensor oc = Tensor::empty({(int64_t)n}, CCUDA_F32), ou = use_neg ? Tensor::empty({(int64_t)n}, CCUDA_F32) : Tensor();
    93	  const int nsteps = (int)s.size() - 1;
    94	  int call = 0;  // one model call per step (euler / res_multistep first order)
    95	  Denoiser den = [&](const Tensor& xs, float sigma) {
    96	    if (o.check_interrupt) o.check_interrupt();
    97	    if (o.sla) {
    98	      const int k = std::min(call, nsteps - 1);
    99	      const bool dense = k < o.dense_first || k >= nsteps - o.dense_last;
   100	      for (Runner* r : {rp.get(), rn.get()}) {
   101	        if (!r) continue;
   102	        r->use_sla = !dense || o.edge_keep > 0;
   103	        r->sla.keep = dense ? o.edge_keep : o.sla_keep;
   104	      }
   105	    }
   106	    if (o.fbc) {
   107	      const float frac = nsteps > 1 ? (float)std::min(call, nsteps - 1) / (float)(nsteps - 1) : 0.f;
   108	      const bool el = frac >= o.fbc_start && frac <= o.fbc_end;
   109	      rp->fbc.eligible = el;
   110	      if (rn) rn->fbc.eligible = el;
   111	    }
   112	    call++;
   113	    const float* xp = xs.ptr<float>();
   114	    rp->forward(sigma, xp, xp + nv, oc.ptr<float>(), oc.ptr<float>() + nv, scale);
   115	    if (use_neg) rn->forward(sigma, xp, xp + nv, ou.ptr<float>(), ou.ptr<float>() + nv, scale);
   116	    Tensor d = Tensor::empty(xs.shape, CCUDA_F32);
   117	    cfg_k<<<nb(n), 256, 0, st()>>>(xp, oc.ptr<float>(), use_neg ? ou.ptr<float>() : nullptr, d.ptr<float>(), sigma,
   118	                                   (float)o.cfg, n);
   119	    if (o.on_call) o.on_call(xs, sigma, d);
   120	    return d;
   121	  };
   122	  DiscreteSchedule ms;
   123	  ms.init_flow(o.shift_v, 1000.f);
   124	  double t0 = now_s();
   125	  Tensor out = ::sample(o.sampler, den, x, s, o.seed, o.progress, &ms);
   126	  CK(cudaStreamSynchronize(st()));
   127	  fprintf(stderr, "h3: sampled %d steps (%s) in %.1f s, %ld tokens", (int)s.size() - 1, o.sampler.c_str(),
   128	          now_s() - t0, (long)rp->seq);
   129	  if (o.fbc) fprintf(stderr, ", block cache %d full / %d reused", rp->fbc.misses, rp->fbc.hits);
   130	  fprintf(stderr, "\n");
   131	  CK(cudaMemcpyAsync(video.data(), out.data(), nv * 4, cudaMemcpyDeviceToDevice, st()));
   132	  scale_k<<<nb(na), 256, 0, st()>>>(out.ptr<float>() + nv, audio.ptr<float>(), 1.f / scale, na);
   133	  CK(cudaStreamSynchronize(st()));
   134	}
   135	
   136	
   137	}  // namespace h3
audio_vae.cu
audio_vae.h
dit.cu
dit.h
guide.cu
guide.h
image_ops.cpp
image_ops.h
kitchen
kitchen.cu
kitchen.h
lora.cu
qwen3vl.cu
qwen3vl.h
qwen3vl_vision.cu
qwen3vl_vision.h
sample.cu
sample.h
te.cu
te.h
upload.cu
upload.h
video_vae.cu
video_vae.h

exec
/bin/bash -lc "git status --short && find ../.. -iname '*sampl*' -o -name 'AGENTS.md' -o -iname '*pi*flow*'" in /mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src
 succeeded in 0ms:
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
Failed to create stream fd: Operation not permitted
 M ../../../../README.md
 M ../../../../harness/config/plugins.yaml
 D ../../../comfy-cuda/README.md
 D ../../../comfy-cuda/plugin.yaml
 D ../../../comfy-cuda/src/main.py
 M ../../plugin.yaml
?? ../../../../harness/dsh
?? ../../../../loras/h3/
?? ../../../automation-gateway/
?? ../
?? ../../../hy-mt3/ortenzya/
?? ../../../ortenzya-caption/
../../engine/build/obj/models/h3/sample.cu.o
../../engine/build/obj/sampling
../../engine/build/obj/sampling/sampling.cu.o
../../engine/src/models/h3/sample.h
../../engine/src/models/h3/sample.cu
../../engine/src/sampling
../../engine/src/sampling/sampling.h
../../engine/src/sampling/sampling.cu

exec
/bin/bash -c 'nl -ba models/h3/lora.cu' in /mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src
 succeeded in 0ms:
     1	// LoRA merging for the MiniMax H3 DiT (see dit.h apply_loras). The VBVR-style LoRAs patch every projection of all
     2	// 50 blocks, so the weights are patched in place (a copy-on-write model would double 40 GB); a different LoRA set
     3	// first restores the patched projections from the checkpoint file.
     4	#include "dit.h"
     5	#include "upload.h"
     6	#include "../../gemm/gemm.h"
     7	#include "../../kernels/ops.h"
     8	#include <cuda_fp16.h>
     9	#include <map>
    10	#include <set>
    11	#include <tuple>
    12	
    13	namespace h3 {
    14	namespace {
    15	cudaStream_t st() { return compute_stream(); }
    16	std::string under(std::string s) {
    17	  for (auto& c : s)
    18	    if (c == '.') c = '_';
    19	  return s;
    20	}
    21	struct Pair {
    22	  std::string prefix, up, down;
    23	};
    24	bool find_pair(const STFile& f, const std::string& p, Pair& out) {
    25	  static const std::pair<const char*, const char*> forms[] = {
    26	      {".lora_up.weight", ".lora_down.weight"}, {".lora_B.weight", ".lora_A.weight"},
    27	      {".lora.up.weight", ".lora.down.weight"}, {".lora_B.default.weight", ".lora_A.default.weight"}};
    28	  for (auto& [u, d] : forms)
    29	    if (f.has(p + u) && f.has(p + d)) {
    30	      out = {p, p + u, p + d};
    31	      return true;
    32	    }
    33	  return false;
    34	}
    35	float scalar(const STTensor& t) {
    36	  switch (t.dtype) {
    37	    case CCUDA_F32: return *(const float*)t.data;
    38	    case CCUDA_F16: return h2f(*(const uint16_t*)t.data);
    39	    case CCUDA_BF16: return bf2f(*(const uint16_t*)t.data);
    40	    default: fail("LoRA alpha has an unsupported dtype");
    41	  }
    42	}
    43	__global__ void add_bf16_k(bf16* w, const float* d, size_t n) {
    44	  size_t i = blockIdx.x * (size_t)blockDim.x + threadIdx.x;
    45	  if (i < n) w[i] = __float2bfloat16_rn(__bfloat162float(w[i]) + d[i]);
    46	}
    47	inline unsigned nb(size_t n) { return (unsigned)((n + 255) / 256); }
    48	
    49	// Diffusers name of a projection (LakonLab pi-H3 adapters; lakonlab_loaders.minimax_h3_to_diffusers). swap: the
    50	// diffusers ff.net.0.proj holds the two SwiGLU halves of mlp.fc1 in the other order.
    51	std::string diffusers_name(const std::string& key, bool& swap) {
    52	  swap = false;
    53	  int i;
    54	  char tail[64];
    55	  if (sscanf(key.c_str(), "blocks.%d.%63s", &i, tail) != 2) return "";
    56	  std::string t = tail, b = "transformer_blocks." + std::to_string(i);
    57	  if (t == "attn.out_proj") return b + ".attn.to_out.0";
    58	  if (t == "mlp.fc1") return swap = true, b + ".ff.net.0.proj";
    59	  if (t == "mlp.fc2") return b + ".ff.net.2";
    60	  return "";
    61	}
    62	__global__ void swap_halves_k(const float* in, float* out, size_t half) {
    63	  size_t i = blockIdx.x * (size_t)blockDim.x + threadIdx.x;
    64	  if (i < 2 * half) out[i] = in[i < half ? i + half : i - half];
    65	}
    66	// Tensors a LakonLab adapter replaces whole ("set" patches): checkpoint key → (model tensor, adapter key).
    67	std::vector<std::tuple<std::string, Tensor*, std::string>> set_targets(Model& m) {
    68	  std::vector<std::tuple<std::string, Tensor*, std::string>> t;
    69	  for (size_t i = 0; i < m.blocks.size(); i++)
    70	    t.push_back({"blocks." + std::to_string(i) + ".adaln_proj.linear.weight", &m.blocks[i].ada_w,
    71	                 "transformer_blocks." + std::to_string(i) + ".adaln_proj.linear.weight"});
    72	  t.push_back({"final_layer.norm.weight", &m.final_norm, "norm_out.norm.weight"});
    73	  t.push_back({"final_layer.adaln_proj.linear.weight", &m.final_ada_w, "norm_out.linear.weight"});
    74	  t.push_back({"final_layer.adaln_proj.linear.bias", &m.final_ada_b, "norm_out.linear.bias"});
    75	  t.push_back({"final_layer.video_out.weight", &m.vout_w, "proj_out.weight"});
    76	  t.push_back({"final_layer.video_out.bias", &m.vout_b, "proj_out.bias"});
    77	  if (m.has_audio) {
    78	    t.push_back({"final_layer.audio_out.weight", &m.aout_w, "audio_proj_out.weight"});
    79	    t.push_back({"final_layer.audio_out.bias", &m.aout_b, "audio_proj_out.bias"});
    80	  }
    81	  return t;
    82	}
    83	// dst (its dtype and shape) ← st, converted on the GPU
    84	void set_tensor(Tensor& dst, const STTensor& st) {
    85	  if ((int64_t)st.nbytes / std::max<int64_t>(1, dtype_size(st.dtype)) != dst.numel())
    86	    fail("h3 adapter: tensor size mismatch");
    87	  Tensor src = Tensor::from_host(st.data, {dst.numel()}, st.dtype);
    88	  ops::convert(src.data(), src.dtype, dst.data(), dst.dtype, (size_t)dst.numel());
    89	}
    90	
    91	// Restores the projections and whole tensors in `keys` from the checkpoint.
    92	void restore(Model& m, const std::vector<std::string>& keys) {
    93	  if (keys.empty()) return;
    94	  std::set<std::string> want(keys.begin(), keys.end());
    95	  STFile f(m.path);
    96	  for (auto& [ck, t, ak] : set_targets(m))
    97	    if (want.count(ck)) set_tensor(*t, f.get(ck));
    98	  Uploader up(f);
    99	  std::vector<std::pair<Lin*, Tensor>> conv;
   100	  for (Lin* l : m.lins()) {
   101	    if (!want.count(l->key)) continue;
   102	    l->q8 = fp8::QWeight{};
   103	    const STTensor& w = f.get(l->key + ".weight");
   104	    if (w.dtype == l->w.dtype) up.add(w, l->w.data());
   105	    else conv.push_back({l, up.tensor(w)});
   106	    if (l->i8()) up.add(f.get(l->key + ".weight_scale"), l->scale.data());
   107	  }
   108	  up.run();
   109	  for (auto& [l, t] : conv) ops::convert(t.data(), t.dtype, l->w.data(), l->w.dtype, (size_t)t.numel());
   110	  CK(cudaStreamSynchronize(st()));
   111	}
   112	}  // namespace
   113	
   114	int apply_loras(Model& m, const std::vector<std::pair<std::string, float>>& want) {
   115	  if (m.applied == want) return 0;
   116	  double t0 = now_s();
   117	  restore(m, m.patched);
   118	  m.patched.clear();
   119	  m.applied.clear();
   120	  std::set<std::string> patched;
   121	  int count = 0;
   122	  for (auto& [path, strength] : want) {
   123	    if (strength == 0) continue;
   124	    STFile f(path);
   125	    std::set<std::string> used;
   126	    // LakonLab adapter (pi-H3): its non-LoRA tensors replace the model's (strength does not scale them)
   127	    for (auto& [ck, t, ak] : set_targets(m))
   128	      if (f.has(ak)) {
   129	        set_tensor(*t, f.get(ak));
   130	        patched.insert(ck);
   131	        used.insert(ak.substr(0, ak.rfind('.')));
   132	      }
   133	    for (Lin* l : m.lins()) {
   134	      Pair pr;
   135	      bool ok = false, swap = false;
   136	      const std::string dn = diffusers_name(l->key, swap);
   137	      for (auto& p : {"lora_unet_" + under(l->key), "diffusion_model." + l->key, "model.diffusion_model." + l->key,
   138	                      "transformer." + l->key, l->key})
   139	        if ((ok = find_pair(f, p, pr))) break;
   140	      if (ok) swap = false;
   141	      else if (!dn.empty()) ok = find_pair(f, dn, pr) || find_pair(f, "transformer." + dn, pr);
   142	      if (!ok) continue;
   143	      const STTensor& u = f.get(pr.up);
   144	      const STTensor& d = f.get(pr.down);
   145	      const int64_t O = u.shape[0], r = u.shape[1], I = d.shape[1];
   146	      if (O != l->N || I != l->K || d.shape[0] != r) {
   147	        fprintf(stderr, "h3 lora: shape mismatch for %s\n", l->key.c_str());
   148	        continue;
   149	      }
   150	      const float alpha = f.has(pr.prefix + ".alpha") ? scalar(f.get(pr.prefix + ".alpha")) : (float)r;
   151	      Tensor u32 = ops::to_dtype(Tensor::from_host(u.data, u.shape, u.dtype), CCUDA_F32);
   152	      Tensor d32 = ops::to_dtype(Tensor::from_host(d.data, d.shape, d.dtype), CCUDA_F32);
   153	      Tensor delta = Tensor::empty({O, I}, CCUDA_F32);
   154	      gemm::matmul((int)O, (int)I, (int)r, u32.data(), (int)r, d32.data(), (int)I, false, delta.data(), (int)I, CCUDA_F32,
   155	                   CCUDA_F32, strength * alpha / (float)r, st());
   156	      const size_t n = (size_t)O * I;
   157	      if (swap) {
   158	        Tensor sw = Tensor::empty({O, I}, CCUDA_F32);
   159	        swap_halves_k<<<nb(n), 256, 0, st()>>>(delta.ptr<float>(), sw.ptr<float>(), n / 2);
   160	        delta = sw;
   161	      }
   162	      if (l->i8()) {
   163	        Tensor w = Tensor::empty({O, I}, CCUDA_BF16);
   164	        h3k::dequantize_int8_convrot(l->w.ptr<int8_t>(), l->scale.ptr<float>(), O, I, w.ptr<bf16>(), st());
   165	        add_bf16_k<<<nb(n), 256, 0, st()>>>(w.ptr<bf16>(), delta.ptr<float>(), n);
   166	        h3k::quantize_int8_convrot_weight(w.ptr<bf16>(), O, I, l->w.ptr<int8_t>(), l->scale.ptr<float>(), st());
   167	      } else {
   168	        add_bf16_k<<<nb(n), 256, 0, st()>>>(l->w.ptr<bf16>(), delta.ptr<float>(), n);
   169	      }
   170	      l->q8 = fp8::QWeight{};
   171	      patched.insert(l->key);
   172	      used.insert(pr.prefix);
   173	      count++;
   174	    }
   175	    size_t unused = 0;
   176	    for (auto& kv : f.tensors) {
   177	      bool hit = false;
   178	      for (auto& p : used)
   179	        if (kv.first.compare(0, p.size(), p) == 0 && kv.first.size() > p.size() && kv.first[p.size()] == '.') hit = true;
   180	      unused += !hit;
   181	    }
   182	    fprintf(stderr, "h3 lora %s: %zu modules applied, %zu keys not loaded\n", path.c_str(), used.size(), unused);
   183	    m.applied.push_back({path, strength});
   184	  }
   185	  m.patched.assign(patched.begin(), patched.end());
   186	  CK(cudaStreamSynchronize(st()));
   187	  fprintf(stderr, "h3 lora: %d projections patched in %.1f s\n", count, now_s() - t0);
   188	  return count;
   189	}
   190	
   191	}  // namespace h3

exec
/bin/bash -c "grep -nE 'sample\\(|den\\(|model\\(|sampler ==' sampling/sampling.cu; grep -rnE 'struct Sla|Sla::run' ." in /mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src
 succeeded in 0ms:
189:  bool discard = sampler == "dpm_2" || sampler == "dpm_2_ancestral" || sampler == "uni_pc" || sampler == "uni_pc_bh2";
269:Tensor sample(const std::string& name, const Denoiser& model, Tensor x, const std::vector<float>& s_in, uint64_t seed,
289:      Tensor den = model(x, s[i]);
297:      Tensor den = model(x, s[i]);
310:      Tensor den = model(x, s[i]);
319:        Tensor den2 = model(x2, s[i + 1]);
330:      Tensor den = model(x, s[i]);
341:        Tensor den2 = model(x2, mid);
355:      Tensor den = model(x, s[i]);
376:      Tensor den = model(x, s[i]);
402:      Tensor den = model(x, s[i]);
423:      Tensor den = model(x, s[i]);
466:      Tensor den = model(x, s[i]);
./models/h3/kitchen.cu:230:void Sla::run(int block, const bf16* qkv, int64_t T, const float* fab, int rot_dim, const bf16* q_w, const bf16* k_w,
./models/h3/kitchen.h:41:struct Sla {

exec
/bin/bash -c "nl -ba models/h3/dit.cu | sed -n '733,758p'; nl -ba dsh_gen.cu | sed -n '355,400p;436,454p'; cat models/h3/sample.h" in /mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src
 succeeded in 0ms:
   733	// Relative L1 change of block 0's residual against the last computed step's: max over the whole sequence, the audio
   734	// rows and each latent frame of the video (NoiraDEVIL's guards). Syncs the stream (a few hundred KB come back).
   735	bool Runner::fbc_decide(int D) {
   736	  fbc_rowsums_k<<<(unsigned)seq, 256, 0, st()>>>(fbc.res.ptr<bf16>(), fbc.prev.ptr<bf16>(), D, fbc.sums.ptr<float>(),
   737	                                                 fbc.sums.ptr<float>() + seq);
   738	  std::vector<float> hs((size_t)2 * seq);
   739	  CK(cudaMemcpyAsync(hs.data(), fbc.sums.data(), hs.size() * 4, cudaMemcpyDeviceToHost, st()));
   740	  CK(cudaStreamSynchronize(st()));
   741	  const float* d = hs.data();
   742	  const float* b = hs.data() + seq;
   743	  auto rel = [&](int64_t r0, int64_t r1) {
   744	    double sd = 0, sb = 0;
   745	    for (int64_t r = r0; r < r1; r++) sd += d[r], sb += b[r];
   746	    return sb > 0 ? sd / std::max(sb, 1e-8) : (sd > 0 ? 1e9 : 0.0);
   747	  };
   748	  double score = rel(0, seq);
   749	  if (n_audio > 0) score = std::max(score, rel(a0, a0 + n_audio));
   750	  if (fbc.temporal && T > 0 && n_video % T == 0) {
   751	    const int64_t per = n_video / T;
   752	    for (int t = 0; t < T; t++) score = std::max(score, rel(v0 + t * per, v0 + (t + 1) * per));
   753	  }
   754	  fbc.last_score = (float)score;
   755	  return std::isfinite(score) && score <= fbc.threshold;
   756	}
   757	
   758	namespace ops3 {
   355	  JVal r = jobj({{"te_s", jnum(t_te)}, {"sample_s", jnum(t_sample)}, {"decode_s", jnum(now_s() - t2)}});
   356	  JVal outs = jarr({});
   357	  for (auto& f : files) outs.a.push_back(jstr(f));
   358	  return jobj({{"outputs", outs}, {"timing", r}});
   359	}
   360	
   361	// ------------------------------------------------------------------ MiniMax H3 / P-H3 shared
   362	constexpr const char* kH3Unet = "10Eros_Max_h3_8stepTURBO_beta7.safetensors";
   363	constexpr const char* kH3Te = "qwen3vl_32b_minimax_h3_int8_convrot.safetensors";
   364	constexpr const char* kH3VaeV = "minimax_h3_video_vae_fp16.safetensors";
   365	constexpr const char* kH3VaeA = "minimax_h3_audio_vae_fp32.safetensors";
   366	constexpr const char* kH3Lora = "h3/external/H3_VBVR_Pro-V2.safetensors";
   367	// pi-H3 1.5 (LakonLab, pi-Flow v2 distillation of MiniMax H3 FL2VA): 2- or 4-step adapters on the official base
   368	constexpr const char* kPiH3Base = "minimax_h3_fl2va_pruned_int8_convrot.safetensors";
   369	constexpr const char* kPiH3Adapter2 = "h3/external/pi_h3_1_5_2step_adapter.safetensors";
   370	constexpr const char* kPiH3Adapter4 = "h3/external/pi_h3_1_5_4step_adapter.safetensors";
   371	
   372	// pi-Flow scheduler (ComfyUI-piFlow piflow_scheduler.py): raw t from max_raw_t down to a final step scaled by
   373	// final_step_size_scale, mapped through the model's time shift; then 0.
   374	std::vector<float> piflow_sigmas(int steps, float shift, float max_raw_t = 1.f, float min_raw_t = 0.f,
   375	                                 float final_scale = 0.5f) {
   376	  std::vector<float> s;
   377	  const float last = (max_raw_t - min_raw_t) * final_scale / (steps - 1 + final_scale) + min_raw_t;
   378	  for (int i = 0; i < steps; i++) {
   379	    const float t = steps == 1 ? max_raw_t : max_raw_t + (last - max_raw_t) * i / (steps - 1);
   380	    s.push_back(t >= 1.f ? 1.f : t <= 0.f ? 0.f : shift * t / (1.f + (shift - 1.f) * t));  // percent_to_sigma(1 - t)
   381	  }
   382	  s.push_back(0.f);
   383	  return s;
   384	}
   385	// The video VAE that decodes: a seamless-anime decoder placed under models/vae wins over the stock one.
   386	std::string h3_decode_vae(const Job& job) {
   387	  std::string name = job.str("video_vae");
   388	  if (!name.empty()) return Job::model_file("vae", name);
   389	  for (auto& f : paths().list_models("vae")) {
   390	    std::string l = f;
   391	    std::transform(l.begin(), l.end(), l.begin(), ::tolower);
   392	    if (l.find("h3") != std::string::npos && l.find("seamless") != std::string::npos) return Job::model_file("vae", f);
   393	  }
   394	  return Job::model_file("vae", kH3VaeV);
   395	}
   396	constexpr const char* kPh3Unet = "p-h3-image_int8_convrot.safetensors";
   397	constexpr const char* kPh3Te = "p-h3-image_text_encoder_int8_convrot.safetensors";
   398	constexpr const char* kPh3Vae = "p-h3-image_vae_int8_convrot.safetensors";
   399	const std::vector<float> kPh3Sigmas = {1.0f, 0.984753f, 0.967905f, 0.951688f, 0.925372f, 0.881923f, 0.810083f, 0.528718f, 0.0f};
   400	constexpr int kFps = 24, kAudioFps = 40;
   436	JVal run_h3(const Job& job) {
   437	  const std::string mode = job.str("mode", "t2v");
   438	  if (mode != "t2v" && mode != "i2v" && mode != "ref") fail("video mode must be t2v, i2v or ref");
   439	  // engine "full" (default): the official FL2VA base at its full 50-step euler schedule, sped up without removing
   440	  // steps (NoiraDEVIL's recipe: first-block residual cache, 15 % sparse attention with dense early / late steps);
   441	  // "pi": pi-H3 1.5, 2 or 4 steps on the same base; "turbo": the 10Eros 8-step checkpoint
   442	  const std::string engine = job.str("engine", "full");
   443	  if (engine != "pi" && engine != "turbo" && engine != "full") fail("h3 engine must be full, pi or turbo");
   444	  const bool pi = engine == "pi", full = engine == "full";
   445	  int W, H;
   446	  job.size(W, H, 640, 384);
   447	  if (W < 64 || H < 64 || W % 32 || H % 32 || W > 2048 || H > 2048) fail("H3 size must be multiples of 32 in 64..2048");
   448	  const int length = (int)job.num("length", 39), steps = (int)job.num("steps", pi ? 2 : full ? 50 : 8);
   449	  if (steps < 1 || steps > 100) fail("steps must be 1..100");
   450	  if (pi && steps != 2 && steps != 4) fail("pi-H3 runs 2 or 4 steps");
   451	  const uint64_t seed = (uint64_t)job.num("seed", 42);
   452	  int frames, LT, AT;
   453	  temporal_shape(length, frames, LT, AT);
   454	
// MiniMax H3 sampling on the packed flow latent (ComfyUI SamplerCustomAdvanced with ModelSamplingAV): the sampler
// carries [video | audio * audio_scale], audio_scale = shift_video / shift_audio; noise is torch.randn for the video,
// then the audio, from one CPU generator (prepare_noise on the nested latent).
#pragma once
#include "dit.h"
#include "te.h"
#include <functional>
#include <string>
#include <vector>

namespace h3 {

struct SampleOpts {
  std::vector<float> sigmas;
  std::string sampler = "res_multistep";
  uint64_t seed = 0;
  bool add_noise = true;
  float shift_v = 12.f, shift_a = 3.f;
  bool sla = false;
  // with sla: the first / last this many steps run dense attention (sparse in between; NoiraDEVIL's schedule)
  int dense_first = 0, dense_last = 0;
  double edge_keep = 0;  // > 0: the "dense" edge steps run sparse at this keep ratio instead of fully dense
  // first-block residual cache (dit.h Runner::Fbc): on, threshold, max hits in a row, the eligible part of the schedule
  bool fbc = false;
  float fbc_threshold = 0.15f, fbc_start = 0.08f, fbc_end = 0.92f;
  int fbc_max_hits = 4;
  double sla_keep = 0.1;
  bool fp8 = false;  // MXFP8 block projections  // topk_ratio = keep_percent / 100 in double, like ComfyUI (0.1f * 45 rounds to 5, not 4)
  double cfg = 1.0;
  std::vector<Keyframe> keyframes;  // guides of the positive conditioning (MiniMaxH3ImageToVideo first / last frame)
  std::vector<Tensor> ref_images;   // reference pictures of the positive conditioning (Runner ref_images)
  std::function<void(int, int)> progress;
  std::function<void()> check_interrupt;
  // debugging: every model call's sampler-space input and denoised output (packed F32 [n])
  std::function<void(const Tensor& x, float sigma, const Tensor& den)> on_call;
};

// video F32 [24, T, H, W] and audio F32 [32, 2, A] (in/out: the latent to start from, then the result).
// neg may be null (no CFG). The LoRAs must already be applied to m.
void sample(const Model& m, const TextCond& pos, const TextCond* neg, Tensor& video, Tensor& audio, int T, int H, int W,
            int A, const SampleOpts& o);

}  // namespace h3

exec
/bin/bash -c "nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '1500,1665p;1780,1920p;2468,2505p'; grep -nE 'has_session_for|SessionPublishGuard|run_gsp_live_session|\\.teardown\\(|by_gpu_mut\\(' src/nvidia/kernel/{gsp_bringup,rmapi_node}.rs" in /mnt/6tb/nvdriver
exec
/bin/bash -c "cd ../daraskDSH/plugins/deepseek-gen/engine/src && nl -ba models/h3/kitchen.cu | sed -n '210,350p'; nl -ba sampling/sampling.cu | sed -n '265,483p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   210	  kmean[h * kHD + d] = s / total;
   211	}
   212	// vscale = max(vamax / 127 * 1.1, 1e-8)
   213	__global__ void vscale_kernel(const float* vamax, float* vscale, int n) {
   214	  int i = blockIdx.x * blockDim.x + threadIdx.x;
   215	  if (i < n) vscale[i] = fmaxf(vamax[i] / 127.0f * 1.1f, 1e-8f);
   216	}
   217	enum { Tp, NTB, NPAD, NQ, qiP, qs, kiP, ksb, vTi, vsc, kciP, kcs, vcT, thr_, cen8_, cens_, idx, cnt, oPart, mPart,
   218	       lPart, statsV, qmean, kPlanScratch = 38, kPlanTotal = 39 };
   219	}  // namespace
   220	
   221	Tensor rope_fab(const bf16* table, int64_t T, int rot_dim, cudaStream_t st) {
   222	  const int half = rot_dim / 2;
   223	  Tensor fab = Tensor::empty({T, rot_dim, 2}, CCUDA_F32, st);
   224	  int64_t n = T * half;
   225	  fab_kernel<<<(unsigned)((n + 255) / 256), 256, 0, st>>>(table, fab.ptr<float>(), T, half);
   226	  CK(cudaGetLastError());
   227	  return fab;
   228	}
   229	
   230	void Sla::run(int block, const bf16* qkv, int64_t T, const float* fab, int rot_dim, const bf16* q_w, const bf16* k_w,
   231	              float eps, int s0, int s1, int q0, int q1, bf16* out, cudaStream_t st) {
   232	  std::optional<prof::Scope> prof_all;  // H3_PROF_INNER=1: the parts below instead of one "sla" entry
   233	  if (prof::enabled() && !getenv("H3_PROF_INNER")) prof_all.emplace("sla");
   234	  const int H = heads;
   235	  int64_t p[48];
   236	  int np = sol_attn_plan(1, (int)T, H, token_aug, p, 48);
   237	  if (np != 40) fail("h3k::Sla: unexpected sol_attn_plan size " + std::to_string(np));
   238	  const int ntb = (int)p[NTB], npad = (int)p[NPAD];
   239	  Tensor ws = Tensor::empty({p[kPlanTotal]}, CCUDA_U8, st);
   240	  char* w = (char*)ws.data();
   241	  // Some slot of the workspace is read before it is written (the last 64-block is partial, 3043 = 47 * 64 + 35):
   242	  // on recycled pool memory the sampled result changed run to run by ~20%. Zeroed, it is deterministic and the
   243	  // same as on fresh memory (h3-test-sla, 99.96% bit-identical to comfy_kitchen). No measurable cost.
   244	  {
   245	    PROF("sla memset " + std::to_string(p[kPlanTotal] >> 20) + "MB");
   246	    CK(cudaMemsetAsync(w, 0, (size_t)p[kPlanTotal], st));
   247	  }
   248	  float* ksums = (float*)(w + p[kPlanScratch]);  // [H, NPAD, 128] post-rope key block sums
   249	  // live tokens per 64-block
   250	  std::vector<float> len_h(ntb, (float)kBlk);
   251	  const int tail = (int)(T - (int64_t)(ntb - 1) * kBlk);
   252	  if (tail < kBlk) len_h[ntb - 1] = (float)tail;
   253	  Tensor lengths = Tensor::from_host(len_h.data(), {ntb}, CCUDA_F32, st);
   254	  float total_len = 0.f;
   255	  for (float l : len_h) total_len += l;  // torch sums 64.0s: exact
   256	
   257	  if ((int)kmean.size() <= block) kmean.resize(block + 1), vscale.resize(block + 1);
   258	  auto produce = [&](const float* km, const float* vs) {
   259	    PROF("sla produce");
   260	    sol_producer_begin(w, 1, (int)T, H, token_aug, st);
   261	    sol_producer_chunk(w, qkv, fab, q_w, k_w, km, vs, nullptr, eps, rot_dim, 0, (int)T, 1, (int)T, H, token_aug, st);
   262	  };
   263	  if (!kmean[block].defined()) {
   264	    // bootstrap: post-rope key sums and V absmax with dummy scales, then produce for real
   265	    Tensor z = Tensor::zeros({H, kHD}, CCUDA_F32, st), one = Tensor::empty({H, kHD}, CCUDA_F32, st);
   266	    fill_kernel<<<(H * kHD + 255) / 256, 256, 0, st>>>(one.ptr<float>(), 1.f, (size_t)H * kHD);
   267	    produce(z.ptr<float>(), one.ptr<float>());
   268	    kmean[block] = Tensor::empty({H, kHD}, CCUDA_F32, st);
   269	    vscale[block] = Tensor::empty({H, kHD}, CCUDA_F32, st);
   270	    kmean_kernel<<<H, kHD, 0, st>>>(ksums, npad, ntb, total_len, kmean[block].ptr<float>());
   271	    vscale_kernel<<<(H * kHD + 255) / 256, 256, 0, st>>>((const float*)(w + p[statsV]), vscale[block].ptr<float>(),
   272	                                                         H * kHD);
   273	  }
   274	  produce(kmean[block].ptr<float>(), vscale[block].ptr<float>());
   275	
   276	  // top-k threshold from the pooled producer outputs
   277	  Tensor threshold;
   278	  std::optional<prof::Scope> prof_topk;
   279	  if (prof::enabled()) prof_topk.emplace("sla topk");
   280	  const int sinks = std::max(0, std::min(s1, ntb) - std::min(s0, ntb));
   281	  const int n_free = ntb - sinks;
   282	  const int kk = std::max(0, std::min(n_free - 1, std::max(1, (int)std::nearbyint((double)keep * n_free))));
   283	  threshold = Tensor::empty({H, ntb}, CCUDA_F32, st);
   284	  if (kk == 0) {
   285	    fill_kernel<<<(unsigned)((H * ntb + 255) / 256), 256, 0, st>>>(threshold.ptr<float>(), INFINITY, (size_t)H * ntb);
   286	  } else {
   287	    Tensor k8 = Tensor::empty({H, kHD, ntb}, CCUDA_F32, st), ksc = Tensor::empty({H, ntb}, CCUDA_F32, st);
   288	    pool_keys_kernel<<<H, kHD, 0, st>>>(ksums, npad, ntb, lengths.ptr<float>(), k8.ptr<float>(), ksc.ptr<float>());
   289	    int P = 1;
   290	    while (P < ntb) P <<= 1;
   291	    const float log2s = (float)(std::pow(128.0, -0.5) * 1.4426950408889634);
   292	    size_t smem = (P + kHD) * sizeof(float);
   293	    if (smem > 48 * 1024) CK(cudaFuncSetAttribute(topk_kernel, cudaFuncAttributeMaxDynamicSharedMemorySize, (int)smem));
   294	    topk_kernel<<<dim3(ntb, H), 256, smem, st>>>((const int8_t*)(w + p[cen8_]), (const float*)(w + p[cens_]),
   295	                                                 k8.ptr<float>(), ksc.ptr<float>(), ntb, P, kk, log2s, s0, s1,
   296	                                                 threshold.ptr<float>());
   297	    CK(cudaGetLastError());
   298	    if (debug) {
   299	      dbg_cen8 = Tensor::empty({H, ntb, kHD}, CCUDA_U8, st), dbg_cens = Tensor::empty({H, ntb}, CCUDA_F32, st);
   300	      CK(cudaMemcpyAsync(dbg_cen8.data(), w + p[cen8_], (size_t)H * ntb * kHD, cudaMemcpyDeviceToDevice, st));
   301	      CK(cudaMemcpyAsync(dbg_cens.data(), w + p[cens_], (size_t)H * ntb * 4, cudaMemcpyDeviceToDevice, st));
   302	      dbg_k8 = k8, dbg_ksc = ksc;
   303	    }
   304	  }
   305	  prof_topk.reset();
   306	  last_threshold = threshold;
   307	  PROF("sla core");
   308	  Tensor kmean_next = Tensor::empty({H, kHD}, CCUDA_F32, st), vamax = Tensor::empty({H, kHD}, CCUDA_F32, st);
   309	  launch_sol_attn_core(w, out, vscale[block].data(), kmean_next.data(), vamax.data(), nullptr, 1, 1, (int)T, H, tau,
   310	                       (float)std::pow(128.0, -0.5), threshold.data(), s0, s1, q0, q1, token_aug, st);
   311	  CK(cudaGetLastError());
   312	  kmean[block] = kmean_next;
   313	  vscale_kernel<<<(H * kHD + 255) / 256, 256, 0, st>>>(vamax.ptr<float>(), vscale[block].ptr<float>(), H * kHD);
   314	  CK(cudaGetLastError());
   315	}
   316	
   317	}  // namespace h3k
   265	  down = std::sqrt(to * to - up * up);
   266	}
   267	}  // namespace
   268	
   269	Tensor sample(const std::string& name, const Denoiser& model, Tensor x, const std::vector<float>& s_in, uint64_t seed,
   270	              const std::function<void(int, int)>& progress, const DiscreteSchedule* ms) {
   271	  std::vector<float> s = s_in;
   272	  const size_t n = x.numel();
   273	  const int steps = (int)s.size() - 1;
   274	  if (steps <= 0) return x;
   275	  auto clone = [&](const Tensor& t) {
   276	    Tensor c = Tensor::empty(t.shape, CCUDA_F32);
   277	    CK(cudaMemcpyAsync(c.data(), t.data(), t.nbytes(), cudaMemcpyDeviceToDevice, compute_stream()));
   278	    return c;
   279	  };
   280	  x = clone(x);
   281	  float* X = x.ptr<float>();
   282	  NoiseSampler noise(seed);
   283	  auto done = [&](int i) {
   284	    if (progress) progress(i + 1, steps);
   285	  };
   286	
   287	  if (name == "euler" || name == "ddim") {
   288	    for (int i = 0; i < steps; i++) {
   289	      Tensor den = model(x, s[i]);
   290	      // x + d*dt, d = (x - den)/sigma
   291	      float dt = s[i + 1] - s[i];
   292	      axpby(X, X, 1 + dt / s[i], den.ptr<float>(), -dt / s[i], nullptr, 0, n);
   293	      done(i);
   294	    }
   295	  } else if (name == "euler_ancestral") {
   296	    for (int i = 0; i < steps; i++) {
   297	      Tensor den = model(x, s[i]);
   298	      float down, up;
   299	      ancestral_step(s[i], s[i + 1], 1.f, down, up);
   300	      float dt = down - s[i];
   301	      axpby(X, X, 1 + dt / s[i], den.ptr<float>(), -dt / s[i], nullptr, 0, n);
   302	      if (s[i + 1] > 0) {
   303	        Tensor e = noise(x);
   304	        axpby(X, X, 1, e.ptr<float>(), up, nullptr, 0, n);
   305	      }
   306	      done(i);
   307	    }
   308	  } else if (name == "heun") {
   309	    for (int i = 0; i < steps; i++) {
   310	      Tensor den = model(x, s[i]);
   311	      float dt = s[i + 1] - s[i];
   312	      Tensor d = Tensor::empty(x.shape, CCUDA_F32);
   313	      axpby(d.ptr<float>(), X, 1 / s[i], den.ptr<float>(), -1 / s[i], nullptr, 0, n);
   314	      if (s[i + 1] == 0) {
   315	        axpby(X, X, 1, d.ptr<float>(), dt, nullptr, 0, n);
   316	      } else {
   317	        Tensor x2 = Tensor::empty(x.shape, CCUDA_F32);
   318	        axpby(x2.ptr<float>(), X, 1, d.ptr<float>(), dt, nullptr, 0, n);
   319	        Tensor den2 = model(x2, s[i + 1]);
   320	        // d2 = (x2 - den2)/s1 ; x = x + (d + d2)/2 * dt
   321	        Tensor d2 = Tensor::empty(x.shape, CCUDA_F32);
   322	        axpby(d2.ptr<float>(), x2.ptr<float>(), 1 / s[i + 1], den2.ptr<float>(), -1 / s[i + 1], nullptr, 0, n);
   323	        axpby(X, X, 1, d.ptr<float>(), dt / 2, d2.ptr<float>(), dt / 2, n);
   324	      }
   325	      done(i);
   326	    }
   327	  } else if (name == "dpm_2" || name == "dpm_2_ancestral") {
   328	    bool anc = name == "dpm_2_ancestral";
   329	    for (int i = 0; i < steps; i++) {
   330	      Tensor den = model(x, s[i]);
   331	      float down = s[i + 1], up = 0;
   332	      if (anc) ancestral_step(s[i], s[i + 1], 1.f, down, up);
   333	      Tensor d = Tensor::empty(x.shape, CCUDA_F32);
   334	      axpby(d.ptr<float>(), X, 1 / s[i], den.ptr<float>(), -1 / s[i], nullptr, 0, n);
   335	      if (down == 0) {
   336	        axpby(X, X, 1, d.ptr<float>(), down - s[i], nullptr, 0, n);
   337	      } else {
   338	        float mid = std::exp((std::log(s[i]) + std::log(down)) / 2);  // sigma_hat.log().lerp(sigma_down.log(), 0.5).exp()
   339	        Tensor x2 = Tensor::empty(x.shape, CCUDA_F32);
   340	        axpby(x2.ptr<float>(), X, 1, d.ptr<float>(), mid - s[i], nullptr, 0, n);
   341	        Tensor den2 = model(x2, mid);
   342	        Tensor d2 = Tensor::empty(x.shape, CCUDA_F32);
   343	        axpby(d2.ptr<float>(), x2.ptr<float>(), 1 / mid, den2.ptr<float>(), -1 / mid, nullptr, 0, n);
   344	        axpby(X, X, 1, d2.ptr<float>(), down - s[i], nullptr, 0, n);
   345	      }
   346	      if (anc && s[i + 1] > 0) {
   347	        Tensor e = noise(x);
   348	        axpby(X, X, 1, e.ptr<float>(), up, nullptr, 0, n);
   349	      }
   350	      done(i);
   351	    }
   352	  } else if (name == "dpmpp_2m") {
   353	    Tensor old;
   354	    for (int i = 0; i < steps; i++) {
   355	      Tensor den = model(x, s[i]);
   356	      float t = -std::log(s[i]), tn = s[i + 1] > 0 ? -std::log(s[i + 1]) : INFINITY;
   357	      float h = tn - t;
   358	      float ratio = s[i + 1] / s[i];  // sigma_fn(t_next)/sigma_fn(t)
   359	      float c = -std::expm1(-h);
   360	      if (!old.defined() || s[i + 1] == 0) {
   361	        axpby(X, X, ratio, den.ptr<float>(), c, nullptr, 0, n);
   362	      } else {
   363	        float h_last = t - (-std::log(s[i - 1]));
   364	        float r = h_last / h;
   365	        // denoised_d = (1 + 1/(2r)) den - 1/(2r) old
   366	        axpby(X, X, ratio, den.ptr<float>(), c * (1 + 1 / (2 * r)), old.ptr<float>(), -c / (2 * r), n);
   367	      }
   368	      old = den;
   369	      done(i);
   370	    }
   371	  } else if (name == "dpmpp_2m_sde" || name == "dpmpp_2m_sde_gpu") {
   372	    // midpoint solver, eta = 1, s_noise = 1
   373	    Tensor old;
   374	    float h_last = 0;
   375	    for (int i = 0; i < steps; i++) {
   376	      Tensor den = model(x, s[i]);
   377	      if (s[i + 1] == 0) {
   378	        CK(cudaMemcpyAsync(X, den.data(), x.nbytes(), cudaMemcpyDeviceToDevice, compute_stream()));
   379	      } else {
   380	        float t = -std::log(s[i]), sv = -std::log(s[i + 1]);
   381	        float h = sv - t, eta_h = h;
   382	        // x = sigma_{i+1}/sigma_i * exp(-eta h) * x + (-h - eta h).expm1().neg() * den
   383	        float a = s[i + 1] / s[i] * std::exp(-eta_h), b = -std::expm1(-h - eta_h);
   384	        if (old.defined()) {
   385	          float r = h_last / h;
   386	          // + 0.5 * (-h - eta h).expm1().neg() * (1/r) * (den - old)
   387	          float cc = 0.5f * b / r;
   388	          axpby(X, X, a, den.ptr<float>(), b + cc, old.ptr<float>(), -cc, n);
   389	        } else {
   390	          axpby(X, X, a, den.ptr<float>(), b, nullptr, 0, n);
   391	        }
   392	        Tensor e = noise(x);
   393	        float amp = s[i + 1] * std::sqrt(-std::expm1(-2 * eta_h));
   394	        axpby(X, X, 1, e.ptr<float>(), amp, nullptr, 0, n);
   395	        h_last = h;
   396	      }
   397	      old = den;
   398	      done(i);
   399	    }
   400	  } else if (name == "lcm") {
   401	    for (int i = 0; i < steps; i++) {
   402	      Tensor den = model(x, s[i]);
   403	      CK(cudaMemcpyAsync(X, den.data(), x.nbytes(), cudaMemcpyDeviceToDevice, compute_stream()));
   404	      if (s[i + 1] > 0) {
   405	        Tensor e = noise(x);
   406	        axpby(X, X, 1, e.ptr<float>(), s[i + 1], nullptr, 0, n);  // EPS noise_scaling
   407	      }
   408	      done(i);
   409	    }
   410	  } else if (name == "er_sde") {
   411	    // ComfyUI sample_er_sde (VP ER-SDE-Solver-3, s_noise 1, max_stage 3)
   412	    bool flow = ms && ms->flow;
   413	    if (flow && s.size() > 1 && s[0] >= 1.f) s[0] = ms->sigma((1.f - 1e-4f) * ms->multiplier);  // offset_first_sigma_for_snr
   414	    std::vector<float> lam(s.size());
   415	    for (size_t i = 0; i < s.size(); i++) {
   416	      // er_lambda = exp(-half_log_snr): flow sigma/(1-sigma), eps sigma
   417	      lam[i] = flow ? s[i] / (1.f - s[i]) : s[i];
   418	    }
   419	    auto scaler = [](double v) { return v * (std::exp(std::pow(v, 0.3)) + 10.0); };
   420	    const int npts = 200;
   421	    Tensor old, old_d;
   422	    for (int i = 0; i < steps; i++) {
   423	      Tensor den = model(x, s[i]);
   424	      int stage = std::min(3, i + 1);
   425	      if (s[i + 1] == 0) {
   426	        CK(cudaMemcpyAsync(X, den.data(), x.nbytes(), cudaMemcpyDeviceToDevice, compute_stream()));
   427	      } else {
   428	        double ls = lam[i], lt = lam[i + 1];
   429	        double as = s[i] / ls, at = s[i + 1] / lt;  // alpha_s, alpha_t
   430	        double r = scaler(lt) / scaler(ls);
   431	        axpby(X, X, (float)(at / as * r), den.ptr<float>(), (float)(at * (1 - r)), nullptr, 0, n);
   432	        Tensor dd;
   433	        if (stage >= 2) {
   434	          double dt = lt - ls, step = -dt / npts, sm = 0, su = 0;
   435	          for (int k = 0; k < npts; k++) {
   436	            double pos = lt + k * step, sp = scaler(pos);
   437	            sm += 1 / sp, su += (pos - ls) / sp;
   438	          }
   439	          sm *= step, su *= step;
   440	          // denoised_d = (den - old) / (ls - lam[i-1])
   441	          dd = Tensor::empty(x.shape, CCUDA_F32);
   442	          double inv = 1.0 / (ls - lam[i - 1]);
   443	          axpby(dd.ptr<float>(), den.ptr<float>(), (float)inv, old.ptr<float>(), (float)-inv, nullptr, 0, n);
   444	          axpby(X, X, 1, dd.ptr<float>(), (float)(at * (dt + sm * scaler(lt))), nullptr, 0, n);
   445	          if (stage >= 3) {
   446	            double inv2 = 1.0 / ((ls - lam[i - 2]) / 2);
   447	            // x += alpha_t (dt^2/2 + s_u scaler(lt)) (dd - old_d) / ((ls - lam[i-2]) / 2)
   448	            float k = (float)(at * (dt * dt / 2 + su * scaler(lt)) * inv2);
   449	            axpby(X, X, 1, dd.ptr<float>(), k, old_d.ptr<float>(), -k, n);
   450	          }
   451	          old_d = dd;
   452	        }
   453	        double var = lt * lt - ls * ls * r * r;
   454	        if (var > 0) {
   455	          Tensor e = noise(x);
   456	          axpby(X, X, 1, e.ptr<float>(), (float)(at * std::sqrt(var)), nullptr, 0, n);
   457	        }
   458	      }
   459	      old = den;
   460	      done(i);
   461	    }
   462	  } else if (name == "res_multistep") {
   463	    // k-diffusion res_multistep with eta 0 (ComfyUI's "res_multistep"): Euler first, then the second-order multistep
   464	    Tensor old;
   465	    for (int i = 0; i < steps; i++) {
   466	      Tensor den = model(x, s[i]);
   467	      if (s[i + 1] == 0 || !old.defined()) {
   468	        float dt = s[i + 1] - s[i];
   469	        axpby(X, X, 1 + dt / s[i], den.ptr<float>(), -dt / s[i], nullptr, 0, n);
   470	      } else {
   471	        float t = -std::log(s[i]), t_old = t, t_next = -std::log(s[i + 1]), t_prev = -std::log(s[i - 1]);
   472	        float h = t_next - t, c2 = (t_prev - t_old) / h;
   473	        float phi1 = std::expm1(-h) / -h, phi2 = (phi1 - 1.f) / -h;
   474	        float b1 = phi1 - phi2 / c2, b2 = phi2 / c2;
   475	        if (std::isnan(b1)) b1 = 0;
   476	        if (std::isnan(b2)) b2 = 0;
   477	        axpby(X, X, std::exp(-h), den.ptr<float>(), h * b1, old.ptr<float>(), h * b2, n);
   478	      }
   479	      old = den;
   480	      done(i);
   481	    }
   482	  } else {
   483	    fail("unknown sampler " + name);

 succeeded in 0ms:
  1500	                &mut host,
  1501	                &mut ws.cmdq,
  1502	                &mut ws.msgq,
  1503	                &mut ws.scratch,
  1504	                &mut ws.tx_payload,
  1505	                &mut ws.rx_payload,
  1506	                false,
  1507	                false,
  1508	                0,
  1509	            );
  1510	            let note_val = match st {
  1511	                Ok(s) => s.0,
  1512	                Err(s) => 0x8000_0000 | s.0,
  1513	            };
  1514	            unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, note_val) };
  1515	        }
  1516	        // `kgspTeardown_TU102` resets the GSP before FWSEC-SB and Booter Unload, so the
  1517	        // engine can no longer write through the addresses it was handed before anything
  1518	        // it addressed is torn down. A failed `UNLOADING_GUEST_DRIVER` leaves GSP-RM
  1519	        // running, which is exactly when that ordering matters.
  1520	        let engine_stopped = if self.pci.is_null() || !reset_gsp_falcon_applies_to(self.family) {
  1521	            false
  1522	        } else {
  1523	            let mut host = GspPciHost {
  1524	                pci: self.pci,
  1525	                reg_save_area: [0; 8],
  1526	                queue: None,
  1527	            };
  1528	            reset_gsp_falcon(&mut host).is_ok()
  1529	        };
  1530	        if let Some(mut dma) = self.dma.take() {
  1531	            if engine_stopped {
  1532	                if let Some(b) = self.bootloader_dma.take() {
  1533	                    b.release(&mut dma);
  1534	                }
  1535	                if let Some(b) = self.crash_report_dma.take() {
  1536	                    b.release(&mut dma);
  1537	                }
  1538	                if let Some(b) = self.signature_dma.take() {
  1539	                    b.release(&mut dma);
  1540	                }
  1541	                if let Some(b) = self.radix3_dma.take() {
  1542	                    b.release(&mut dma);
  1543	                }
  1544	                release_radix3_data(&mut self.radix3_data, &mut dma);
  1545	                if let Some(b) = self.msgq_dma.take() {
  1546	                    b.release(&mut dma);
  1547	                }
  1548	                if let Some(b) = self.cmdq_dma.take() {
  1549	                    b.release(&mut dma);
  1550	                }
  1551	                if let Some(b) = self.wpr_dma.take() {
  1552	                    b.release(&mut dma);
  1553	                }
  1554	                let _ = dma.close_in_place();
  1555	            }
  1556	            // If the engine could not be stopped, everything it can address stays
  1557	            // allocated: only the host-side descriptors are dropped.
  1558	        }
  1559	        if !self.workspace.is_null() {
  1560	            let raw = self.workspace;
  1561	            self.workspace = ptr::null_mut();
  1562	            let _ = unsafe { nv_rs_clock_store_free(raw.cast()) };
  1563	        }
  1564	        self.active = false;
  1565	        self.gpu_id = 0;
  1566	        self.pci = ptr::null_mut();
  1567	    }
  1568	}
  1569	
  1570	struct GspSessionPool {
  1571	    sessions: [LiveGspSession; MAX_GSP_SESSIONS],
  1572	}
  1573	
  1574	impl GspSessionPool {
  1575	    const fn new() -> Self {
  1576	        Self {
  1577	            sessions: [const { LiveGspSession::empty() }; MAX_GSP_SESSIONS],
  1578	        }
  1579	    }
  1580	
  1581	    /// Teardown lookup: the session of exactly `gpu_id`; `0` is a real GPU id here, never a
  1582	    /// wildcard (Codex round 47, M5).
  1583	    fn exact_mut(&mut self, gpu_id: u32) -> Option<&mut LiveGspSession> {
  1584	        self.sessions
  1585	            .iter_mut()
  1586	            .find(|s| s.active && s.gpu_id == gpu_id)
  1587	    }
  1588	
  1589	    /// Forwarding lookup (`0` = "the only live GPU"); never used to tear a session down.
  1590	    fn by_gpu_mut(&mut self, gpu_id: u32) -> Option<&mut LiveGspSession> {
  1591	        if gpu_id == 0 {
  1592	            // "Any GPU" is only unambiguous with exactly one live session; forwarding an RM
  1593	            // call to the wrong GPU is worse than not forwarding it (Codex round 10, J5, until
  1594	            // calls are routed by the GPU that owns their objects).
  1595	            if self.sessions.iter().filter(|s| s.active).count() != 1 {
  1596	                return None;
  1597	            }
  1598	            self.sessions.iter_mut().find(|s| s.active)
  1599	        } else {
  1600	            self.sessions
  1601	                .iter_mut()
  1602	                .find(|s| s.active && s.gpu_id == gpu_id)
  1603	        }
  1604	    }
  1605	
  1606	    fn any_active(&self) -> bool {
  1607	        self.sessions.iter().any(|s| s.active)
  1608	    }
  1609	
  1610	    fn has_active(&self, gpu_id: u32) -> bool {
  1611	        self.sessions
  1612	            .iter()
  1613	            .any(|s| s.active && (gpu_id == 0 || s.gpu_id == gpu_id))
  1614	    }
  1615	
  1616	    /// Exact lookup: unlike [`Self::has_active`], `0` is a real GPU id and not a wildcard.
  1617	    fn has_session(&self, gpu_id: u32) -> bool {
  1618	        self.sessions.iter().any(|s| s.active && s.gpu_id == gpu_id)
  1619	    }
  1620	
  1621	    #[inline(never)]
  1622	    #[allow(clippy::too_many_arguments)]
  1623	    fn install(
  1624	        &mut self,
  1625	        gpu_id: u32,
  1626	        pci: *mut c_void,
  1627	        family: ArchFamily,
  1628	        indices: RingIndices,
  1629	        mut dma: LinuxDma,
  1630	        wpr_dma: DmaBuffer,
  1631	        cmdq_dma: DmaBuffer,
  1632	        msgq_dma: DmaBuffer,
  1633	        mut workspace: HeapWorkspace,
  1634	    ) -> Result<(), i32> {
  1635	        if let Some(existing) = self
  1636	            .sessions
  1637	            .iter_mut()
  1638	            .find(|s| s.active && s.gpu_id == gpu_id)
  1639	        {
  1640	            existing.teardown();
  1641	        }
  1642	        let Some(slot) = self.sessions.iter_mut().find(|s| !s.active) else {
  1643	            // No slot will take these buffers. The GPU has already booted, so its GSP is
  1644	            // running with these addresses: stop it first, exactly as the non-install path
  1645	            // does. `DmaBuffer` has no `Drop`, so whatever cannot be released safely is
  1646	            // leaked deliberately rather than freed under a live engine.
  1647	            let engine_stopped = if pci.is_null() || !reset_gsp_falcon_applies_to(family) {
  1648	                false
  1649	            } else {
  1650	                let mut host = GspPciHost {
  1651	                    pci,
  1652	                    reg_save_area: [0; 8],
  1653	                    queue: None,
  1654	                };
  1655	                reset_gsp_falcon(&mut host).is_ok()
  1656	            };
  1657	            if engine_stopped {
  1658	                let state = workspace.as_mut();
  1659	                if let Some(b) = state.bootloader_dma.take() {
  1660	                    b.release(&mut dma);
  1661	                }
  1662	                if let Some(b) = state.crash_report_dma.take() {
  1663	                    b.release(&mut dma);
  1664	                }
  1665	                if let Some(b) = state.signature_dma.take() {
  1780	    let key = gpu_id.wrapping_add(1);
  1781	    R595_RECOVERY_OVERFLOW.load(Ordering::Acquire)
  1782	        || R595_RECOVERY.iter().any(|s| s.load(Ordering::Acquire) == key)
  1783	        || r595_cleanup_pending(gpu_id)
  1784	}
  1785	
  1786	/// Whether `gpu_id` still has parked R595 memory (either reason). Callers hold the R595
  1787	/// boot claim.
  1788	fn r595_cleanup_pending(gpu_id: u32) -> bool {
  1789	    unsafe { (*ptr::addr_of!(R595_PARKED)).iter().any(|p| p.active && p.gpu_id == gpu_id) }
  1790	}
  1791	
  1792	/// Whether `park_r595` has a free slot. Callers hold the R595 boot claim.
  1793	fn r595_park_slot_free() -> bool {
  1794	    unsafe { (*ptr::addr_of!(R595_PARKED)).iter().any(|p| !p.active) }
  1795	}
  1796	
  1797	/// Keeps `ws` and `dma` alive for `gpu_id`. With no free slot they are leaked on purpose
  1798	/// (still never freed under a possibly live device).
  1799	#[inline(never)]
  1800	fn park_r595(gpu_id: u32, ws: HeapWorkspace, dma: LinuxDma, reset_required: bool) {
  1801	    let parked = unsafe { &mut *ptr::addr_of_mut!(R595_PARKED) };
  1802	    let slot = parked.iter_mut().find(|p| !p.active);
  1803	    if reset_required || slot.is_none() {
  1804	        // With no slot left nothing else would block a new boot of this GPU.
  1805	        r595_latch_recovery(gpu_id);
  1806	    }
  1807	    match slot {
  1808	        Some(slot) => {
  1809	            slot.gpu_id = gpu_id;
  1810	            slot.active = true;
  1811	            slot.reset_required = reset_required;
  1812	            slot.workspace = ws.into_raw();
  1813	            slot.dma = Some(dma);
  1814	        }
  1815	        None => {
  1816	            let _ = ws.into_raw();
  1817	            mem::forget(dma);
  1818	        }
  1819	    }
  1820	}
  1821	
  1822	/// Returns `true` if `gpu_id` (or any GPU when `gpu_id == 0`) has an active live GSP-RM RPC session.
  1823	pub fn has_active_session(gpu_id: u32) -> bool {
  1824	    unsafe { (*ptr::addr_of!(GSP_SESSIONS)).has_active(gpu_id) }
  1825	}
  1826	
  1827	/// Returns `true` if `gpu_id` (exact match, `0` included) has an active live GSP-RM
  1828	/// session. `nv_rs_gpu_first_open` uses it to reuse a session instead of booting GSP a
  1829	/// second time for a GPU that already owns one.
  1830	pub fn has_session_for(gpu_id: u32) -> bool {
  1831	    unsafe { (*ptr::addr_of!(GSP_SESSIONS)).has_session(gpu_id) }
  1832	}
  1833	
  1834	/// Returns `true` if any Turing–Blackwell GPU has an active live GSP-RM RPC session.
  1835	pub fn any_active_session() -> bool {
  1836	    unsafe { (*ptr::addr_of!(GSP_SESSIONS)).any_active() }
  1837	}
  1838	
  1839	/// Sends `UNLOADING_GUEST_DRIVER` (`0x2f`) and tears down the live GSP-RM session of exactly
  1840	/// `gpu_id`, taking the forwarding lock (`nv_rs_rmapi_lock`) for it. Lock order: a caller may
  1841	/// hold the RM API lock, never `nv_rs_rmapi_lock` (use [`teardown_gsp_rm_locked`] then).
  1842	#[inline(never)]
  1843	pub fn teardown_gsp_rm(gpu_id: u32) {
  1844	    let _publish = SessionPublishGuard::acquire();
  1845	    unsafe { teardown_gsp_rm_locked(gpu_id) };
  1846	}
  1847	
  1848	/// As [`teardown_gsp_rm`], for a caller that already holds `nv_rs_rmapi_lock` (RM API node
  1849	/// release, the publish guard of `run_gsp_live_session`). Forwarding reads the pool under the
  1850	/// same lock, so no forwarded call can hold the session's DMA context while it goes, and the
  1851	/// lookup is exact: GPU id 0 is not a wildcard for teardown (Codex round 47, M5).
  1852	///
  1853	/// # Safety
  1854	/// The caller holds `nv_rs_rmapi_lock` (checked with lockdep / a warning in the kernel).
  1855	#[inline(never)]
  1856	pub unsafe fn teardown_gsp_rm_locked(gpu_id: u32) {
  1857	    unsafe { nv_rs_rmapi_session_assert_held() };
  1858	    let pool = unsafe { &mut *ptr::addr_of_mut!(GSP_SESSIONS) };
  1859	    if let Some(session) = pool.exact_mut(gpu_id) {
  1860	        session.teardown();
  1861	    }
  1862	}
  1863	
  1864	/// Keeps a live GSP-RM session (`bringup=9` / `runtime_engines=1`) for as long as the GPU's
  1865	/// runtime owner runs (Codex round 10, J3/J4): the first-open thread parks the way the GV100
  1866	/// runtime does, so the opening file succeeds instead of reading `-EIO`; a stop request (last
  1867	/// close, PCI removal, suspend) wakes it, and the session is withdrawn and torn down under
  1868	/// the forwarding lock. Returns when the session is gone.
  1869	pub fn run_gsp_live_session(pci: *mut c_void) {
  1870	    extern "C" {
  1871	        fn nv_rs_runtime_park(pci: *mut c_void);
  1872	        fn nv_rs_runtime_current_is_worker(pci: *mut c_void) -> bool;
  1873	        fn nv_rs_runtime_worker_parked(pci: *mut c_void) -> bool;
  1874	        fn nv_rs_rm_api_lock();
  1875	        fn nv_rs_rm_api_unlock();
  1876	    }
  1877	    let gpu_id = unsafe { nv_rs_pci_gpu_id(pci) };
  1878	    if !has_active_session(gpu_id) {
  1879	        return;
  1880	    }
  1881	    // Only the GPU's runtime worker parks (Codex round 46). A first-open on any other thread
  1882	    // (the diagnostic node) leaves a session a parked worker owns alone; one it installed
  1883	    // itself has no owner to keep it, so it is torn down again, as before level 9 existed.
  1884	    if !unsafe { nv_rs_runtime_current_is_worker(pci) } {
  1885	        if !unsafe { nv_rs_runtime_worker_parked(pci) } {
  1886	            teardown_gsp_rm(gpu_id);
  1887	        }
  1888	        return;
  1889	    }
  1890	    // `nv_rs_runtime_park` expects the RM API lock held: it drops it on the first park (so
  1891	    // other GPUs can initialize), completes GV100-only GR-reset/HSHUB requests with -ENOSYS,
  1892	    // and takes the lock back when stop is requested.
  1893	    unsafe { nv_rs_rm_api_lock() };
  1894	    unsafe { nv_rs_runtime_park(pci) };
  1895	    // Lock order rm_api -> nv_rs_rmapi_lock, as everywhere else.
  1896	    teardown_gsp_rm(gpu_id);
  1897	    unsafe { nv_rs_rm_api_unlock() };
  1898	}
  1899	
  1900	/// Tears down all live GSP-RM sessions (sending `UNLOADING_GUEST_DRIVER` on each) during shutdown.
  1901	///
  1902	/// # Safety
  1903	/// The caller holds `nv_rs_rmapi_lock` (the shutdown close of the RM API node).
  1904	#[inline(never)]
  1905	pub unsafe fn teardown_all_gsp_sessions() {
  1906	    unsafe { nv_rs_rmapi_session_assert_held() };
  1907	    let pool = unsafe { &mut *ptr::addr_of_mut!(GSP_SESSIONS) };
  1908	    for session in pool.sessions.iter_mut() {
  1909	        if session.active {
  1910	            session.teardown();
  1911	        }
  1912	    }
  1913	}
  1914	
  1915	/// Forwards an RM ioctl escape (`ALLOC` `0x2b`, `CONTROL` `0x2a`, `FREE` `0x29`,
  1916	/// `DUP_OBJECT` `0x34`, `MAP_MEMORY_DMA` `0x57`) over the live GSP-RM RPC command queue
  1917	/// for `gpu_id`.
  1918	///
  1919	/// Returns `Some(status)` when forwarded to GSP-RM (with `top` status word and `params`
  1920	/// updated in-place), or `None` when no GSP-RM session owns `gpu_id` or the escape is
  2468	    fn nv_rs_rmapi_session_lock();
  2469	    fn nv_rs_rmapi_session_unlock();
  2470	    fn nv_rs_rmapi_session_assert_held();
  2471	}
  2472	
  2473	/// Holds `nv_rs_rmapi_lock` (the lock RM ioctl forwarding reads the session pool under)
  2474	/// while a live session is published or withdrawn (Codex round 10, J1). Only taken by the
  2475	/// GPU's first-open thread, which never waits on anything while holding it.
  2476	pub(crate) struct SessionPublishGuard;
  2477	
  2478	impl SessionPublishGuard {
  2479	    pub(crate) fn acquire() -> Self {
  2480	        unsafe { nv_rs_rmapi_session_lock() };
  2481	        SessionPublishGuard
  2482	    }
  2483	}
  2484	
  2485	impl Drop for SessionPublishGuard {
  2486	    fn drop(&mut self) {
  2487	        unsafe { nv_rs_rmapi_session_unlock() };
  2488	    }
  2489	}
  2490	
  2491	/// Containment only: stops new requests from the function.
  2492	unsafe fn nv_rs_bus_master_off(pci: *mut core::ffi::c_void) -> i32 {
  2493	    unsafe { nv_rs_pci_bus_master(pci, false) }
  2494	}
  2495	
  2496	/// Builds the two init-RPC payloads into the workspace: `GspSystemInfo` from the PCI
  2497	/// function (`_kgspPrepareSystemInfo`) and the stock registry table
  2498	/// (`_kgspPrepareRegistry`, `nv-reg.h` defaults).
  2499	#[inline(never)]
  2500	fn prepare_r595_payloads(
  2501	    ws: &mut GspWorkspace,
  2502	    dma: &mut LinuxDma,
  2503	    pci: *mut core::ffi::c_void,
  2504	) -> Result<(), i32> {
  2505	    use nv_rs_core::gpu::{gsp_registry_595, gsp_sysinfo_595};
src/nvidia/kernel/gsp_bringup.rs:1590:    fn by_gpu_mut(&mut self, gpu_id: u32) -> Option<&mut LiveGspSession> {
src/nvidia/kernel/gsp_bringup.rs:1640:            existing.teardown();
src/nvidia/kernel/gsp_bringup.rs:1830:pub fn has_session_for(gpu_id: u32) -> bool {
src/nvidia/kernel/gsp_bringup.rs:1844:    let _publish = SessionPublishGuard::acquire();
src/nvidia/kernel/gsp_bringup.rs:1849:/// release, the publish guard of `run_gsp_live_session`). Forwarding reads the pool under the
src/nvidia/kernel/gsp_bringup.rs:1860:        session.teardown();
src/nvidia/kernel/gsp_bringup.rs:1869:pub fn run_gsp_live_session(pci: *mut c_void) {
src/nvidia/kernel/gsp_bringup.rs:1910:            session.teardown();
src/nvidia/kernel/gsp_bringup.rs:1930:    let session = pool.by_gpu_mut(gpu_id)?;
src/nvidia/kernel/gsp_bringup.rs:2476:pub(crate) struct SessionPublishGuard;
src/nvidia/kernel/gsp_bringup.rs:2478:impl SessionPublishGuard {
src/nvidia/kernel/gsp_bringup.rs:2481:        SessionPublishGuard
src/nvidia/kernel/gsp_bringup.rs:2485:impl Drop for SessionPublishGuard {
src/nvidia/kernel/gsp_bringup.rs:3314:    let _publish = SessionPublishGuard::acquire();
src/nvidia/kernel/gsp_bringup.rs:3372:    if level >= 9 && has_session_for(unsafe { nv_rs_pci_gpu_id(pci) }) {
src/nvidia/kernel/gsp_bringup.rs:3547:            let _publish = SessionPublishGuard::acquire();
src/nvidia/kernel/rmapi_node.rs:441:        match (&mut *ptr::addr_of_mut!(LIVE_ENGINES)).by_gpu_mut(info.gpu) {
src/nvidia/kernel/rmapi_node.rs:499:    if let Some(eng) = (&mut *ptr::addr_of_mut!(LIVE_ENGINES)).by_gpu_mut(info.gpu) {
src/nvidia/kernel/rmapi_node.rs:540:        if let Some(eng) = (&mut *ptr::addr_of_mut!(LIVE_ENGINES)).by_gpu_mut(info.gpu) {
src/nvidia/kernel/rmapi_node.rs:840:        .by_gpu_mut(gpu_id)?
src/nvidia/kernel/rmapi_node.rs:860:        .by_gpu_mut(gpu_id)?
src/nvidia/kernel/rmapi_node.rs:886:        .by_gpu_mut(gpu_id)?
src/nvidia/kernel/rmapi_node.rs:911:        .by_gpu_mut(gpu_id)?
src/nvidia/kernel/rmapi_node.rs:933:    if let Some(eng) = (&mut *ptr::addr_of_mut!(LIVE_ENGINES)).by_gpu_mut(gpu_id) {
src/nvidia/kernel/rmapi_node.rs:948:    if let Some(eng) = (&mut *ptr::addr_of_mut!(LIVE_ENGINES)).by_gpu_mut(gpu_id) {
src/nvidia/kernel/rmapi_node.rs:963:    if let Some(eng) = (&mut *ptr::addr_of_mut!(LIVE_ENGINES)).by_gpu_mut(gpu_id) {
src/nvidia/kernel/rmapi_node.rs:979:    if let Some(eng) = (&mut *ptr::addr_of_mut!(LIVE_ENGINES)).by_gpu_mut(gpu_id) {
src/nvidia/kernel/rmapi_node.rs:996:    if let Some(eng) = (&mut *ptr::addr_of_mut!(LIVE_ENGINES)).by_gpu_mut(gpu_id) {
src/nvidia/kernel/rmapi_node.rs:1075:        let Some(eng) = (&mut *ptr::addr_of_mut!(LIVE_ENGINES)).by_gpu_mut(gpu_id) else {
src/nvidia/kernel/rmapi_node.rs:1839:        if freed > 0 && crate::gsp_bringup::has_session_for(gpu_id) {

exec
/bin/bash -c "nl -ba src/nvidia/kernel/bar1_bringup.rs | sed -n '660,805p'; nl -ba src/nvidia/kernel/rmapi_node.rs | sed -n '735,850p;1620,1659p;1815,1850p'; grep -rnE --include='*.rs' --include='*.c' 'run_gsp_live_session\\(|nv_rs_rmapi_gpu_release\\(|nv_rs_rmapi_node_close\\(|nv_rs_runtime_park\\(' src kernel-open" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   660	/// 2 MiB huge pages so CPU `mmap` of `0x40` VRAM allocations works directly.
   661	#[cfg(not(nv_rs_edu_guest))]
   662	#[inline(never)]
   663	pub(crate) fn run_runtime_hold(
   664	    guard: &mut LockedGpuRegisters,
   665	    plan: &bar2_setup::Plan,
   666	    computed: &placement::Placement,
   667	    default_us: u32,
   668	    main_ctx_size: u64,
   669	    nvlink_ready: bool,
   670	    golden: &nv_rs_core::gpu::gr_golden::GoldenRegions<'_>,
   671	    on_gr_reset: &mut dyn FnMut(&mut LockedGpuRegisters) -> bool,
   672	    on_tick: &mut dyn FnMut(&mut LockedGpuRegisters),
   673	    on_hshub_update: &mut dyn FnMut(&mut LockedGpuRegisters, u32, u32, u32, u32) -> bool,
   674	) {
   675	    const BAR2_BASE_RUNTIME: u32 = 0x10_0000;
   676	    const IDENTITY_BYTES: u64 = 0x7fe0_0000; // 2 GiB - 2 MiB (4 PDE0s starting at VA 0x20_0000)
   677	    let pci = guard.pci_token();
   678	    let mut aperture = 0u64;
   679	    if unsafe { nv_rs_pci_bar1_bytes(pci, &mut aperture) } != 0 || aperture == 0 {
   680	        return;
   681	    }
   682	    let Some(pages) = pool(computed) else {
   683	        return;
   684	    };
   685	    let mut io = Bar1Io {
   686	        registers: guard,
   687	        default_us,
   688	        deadline_ns: 0,
   689	        pool: pages,
   690	        used: [false; POOL],
   691	        placed: 0,
   692	        bar2_base: BAR2_BASE_RUNTIME,
   693	    };
   694	    let Some(storage) = Storage::zeroed(core::mem::size_of::<Space>())
   695	        .filter(|storage| storage.aligned_for::<Space>())
   696	    else {
   697	        return;
   698	    };
   699	    let space = unsafe { &mut *storage.pointer.cast::<Space>().as_ptr() };
   700	    let inputs = space.set_inputs(bar1_setup::Inputs {
   701	        aperture: bar1_setup::aperture_bytes(aperture, None),
   702	        instance_block: computed.bar1_instance_block(),
   703	        mailbox: bar1_setup::mailbox_reserved(false, false, 0),
   704	    });
   705	    if inputs.is_err() {
   706	        return;
   707	    }
   708	    let mapped_va = if space.instance_block_zero(&mut io, plan).is_ok()
   709	        && space.init(&mut io, plan) == Ok(NvStatus::OK)
   710	    {
   711	        let map_bytes = IDENTITY_BYTES.min(aperture / 2);
   712	        let mapped = space
   713	            .map(
   714	                &mut io,
   715	                plan,
   716	                Mapping {
   717	                    address: 0,
   718	                    bytes: map_bytes,
   719	                    page: PageSize::Huge,
   720	                    downward: false,
   721	                    read_only: false,
   722	                },
   723	            )
   724	            .ok()
   725	            .and_then(Result::ok);
   726	        io.note(
   727	            NOTE_MAP,
   728	            mapped.map_or(u32::MAX, |va| (va >> 12) as u32),
   729	        );
   730	        unsafe {
   731	            crate::rmapi_node::activate_runtime(
   732	                pci,
   733	                main_ctx_size,
   734	                mapped.unwrap_or(0),
   735	                computed.usable,
   736	                nvlink_ready,
   737	                golden,
   738	            );
   739	            loop {
   740	                match nv_rs_runtime_park_wait(pci) {
   741	                    0 => break,
   742	                    1 => {
   743	                        let ok = on_gr_reset(io.registers);
   744	                        nv_rs_runtime_gr_reset_complete(pci, if ok { 0 } else { -5 });
   745	                    }
   746	                    3 => {
   747	                        let mut cfg = [0u32; 4];
   748	                        nv_rs_runtime_hshub_get_args(pci, cfg.as_mut_ptr());
   749	                        let ok = on_hshub_update(io.registers, cfg[0], cfg[1], cfg[2], cfg[3]);
   750	                        nv_rs_runtime_hshub_complete(pci, if ok { 0 } else { -5 });
   751	                    }
   752	                    _ => {
   753	                        on_tick(io.registers);
   754	                    }
   755	                }
   756	            }
   757	            crate::rmapi_node::deactivate_runtime(pci);
   758	        }
   759	        mapped
   760	    } else {
   761	        None
   762	    };
   763	    if let Some(va) = mapped_va {
   764	        let _ = space.unmap(&mut io, plan, va);
   765	    }
   766	    if space.root().is_some() {
   767	        let _ = space.destroy(&mut io, plan);
   768	    }
   769	    let _ = bar1_setup::unbind(&mut io);
   770	    space.unbound();
   771	    for slot in 0..io.placed {
   772	        let offset = u64::from(BAR2_BASE_RUNTIME) + u64::from(slot) * PAGE;
   773	        if let Ok(at) = plan.entry_offset(offset) {
   774	            let _ = bar1_setup::Io::bar2_write64(&mut io, at, bar2_setup::SPARSE_PTE);
   775	        }
   776	    }
   777	    if io.placed != 0 {
   778	        let _ = bar2_setup::flush_page_read(&mut io, plan)
   779	            .and_then(|()| bar2_setup::invalidate_bar(&mut io, plan));
   780	    }
   781	}
   735	        let eng_st = rd(0x00_2640);
   736	        let busy = ((gr_st >> 20) != 0xbad && gr_st != 0)
   737	            || ((eng_st >> 20) != 0xbad && (eng_st & 0x8000_0000) != 0);
   738	        let sample = if busy { 100u32 } else { 0u32 };
   739	        let u = (f.live_gpu_util_pct + sample) / 2;
   740	        f.live_gpu_util_pct = u;
   741	        u
   742	    };
   743	    if let Some(mw) = hw_power_mw.filter(|mw| (10_000..=350_000).contains(mw)) {
   744	        f.live_power_mw = mw;
   745	    } else {
   746	        let temp_delta = (f.temp_celsius.max(30) - 30) as u32;
   747	        f.live_power_mw = (39_500u32)
   748	            .saturating_add(util.saturating_mul(1_800))
   749	            .saturating_add(temp_delta.saturating_mul(600))
   750	            .min(300_000);
   751	    }
   752	    #[cfg(not(test))]
   753	    {
   754	        extern "C" {
   755	            fn nv_rs_hwmon_update(
   756	                gpu_id: u32,
   757	                temp_c: u32,
   758	                power_mw: u32,
   759	                volt_uv: u32,
   760	                gpc_mhz: u32,
   761	                mem_mhz: u32,
   762	                gpu_util_pct: u32,
   763	                mem_util_pct: u32,
   764	            );
   765	        }
   766	        nv_rs_hwmon_update(
   767	            gpu_id,
   768	            f.temp_celsius.max(0) as u32,
   769	            f.live_power_mw,
   770	            f.live_volt_uv,
   771	            f.live_gpc_khz / 1000,
   772	            f.live_mclk_khz / 1000,
   773	            f.live_gpu_util_pct,
   774	            f.live_mem_util_pct,
   775	        );
   776	    }
   777	}
   778	
   779	/// Activates a Maxwell (`GM107`–`GM206`) or Pascal (`GP100`–`GP108`) pre-GSP live engine.
   780	#[cfg(not(nv_rs_edu_guest))]
   781	pub(crate) unsafe fn activate_legacy_runtime(
   782	    pci: *mut core::ffi::c_void,
   783	    profile: &'static nv_rs_core::gpu::legacy_hal::chip::ChipProfile,
   784	    main_ctx_size: u64,
   785	) {
   786	    extern "C" {
   787	        fn nv_rs_pci_gpu_id(pci: *mut core::ffi::c_void) -> u32;
   788	    }
   789	    let node_ptr = RMAPI_NODE_PTR;
   790	    if node_ptr.is_null() {
   791	        return;
   792	    }
   793	    let node = &mut *node_ptr;
   794	    let gpu_id = nv_rs_pci_gpu_id(pci);
   795	    if gpu_id == u32::MAX {
   796	        return;
   797	    }
   798	    if let Some(facts) = node.gpus.facts_mut(gpu_id) {
   799	        facts.video = Some(nv_rs_core::rmapi::memory::VideoRegion {
   800	            base: 0,
   801	            last: 0x3_dfff_ffff,
   802	        });
   803	    }
   804	    (&mut *ptr::addr_of_mut!(LIVE_ENGINES)).activate_legacy(gpu_id, pci, profile, main_ctx_size);
   805	    crate::modeset_ffi::register_live_gpu(gpu_id);
   806	}
   807	
   808	/// Deactivates the live GV100/legacy/GSP-RM engine before teardown.
   809	#[cfg(not(nv_rs_edu_guest))]
   810	pub(crate) unsafe fn deactivate_runtime(pci: *mut core::ffi::c_void) {
   811	    extern "C" {
   812	        fn nv_rs_pci_gpu_id(pci: *mut core::ffi::c_void) -> u32;
   813	    }
   814	    let gpu_id = nv_rs_pci_gpu_id(pci);
   815	    if gpu_id != u32::MAX {
   816	        // Exact GPU, under the forwarding lock (Codex round 47, M5): a GV100 deactivate must
   817	        // never reach another GPU's R595 session through the "only live GPU" wildcard.
   818	        crate::gsp_bringup::teardown_gsp_rm(gpu_id);
   819	        (&mut *ptr::addr_of_mut!(LIVE_ENGINES)).deactivate_gpu(gpu_id);
   820	        let node_ptr = RMAPI_NODE_PTR;
   821	        if !node_ptr.is_null() {
   822	            let node = &mut *node_ptr;
   823	            if let Some(facts) = node.gpus.facts_mut(gpu_id) {
   824	                facts.video = None;
   825	            }
   826	        }
   827	    }
   828	}
   829	
   830	/// Issues an exact GV100 GPU MMU TLB invalidate (`0x100cb8/0x100cec/0x100cbc`) + FB flush
   831	/// on `gpu_id` (or all active GPUs if `gpu_id == 0`).
   832	#[cfg(not(nv_rs_edu_guest))]
   833	pub(crate) unsafe fn flush_gpu_tlb(gpu_id: u32, pdb_phys: u64) {
   834	    (&mut *ptr::addr_of_mut!(LIVE_ENGINES)).flush_gpu_tlb(gpu_id, pdb_phys);
   835	}
   836	
   837	#[cfg(not(nv_rs_edu_guest))]
   838	pub(crate) unsafe fn uvm_hw_create_vas(gpu_id: u32) -> Option<(u64, u64)> {
   839	    (&mut *ptr::addr_of_mut!(LIVE_ENGINES))
   840	        .by_gpu_mut(gpu_id)?
   841	        .uvm_create_vas()
   842	}
   843	
   844	#[cfg(nv_rs_edu_guest)]
   845	pub(crate) unsafe fn uvm_hw_create_vas(_gpu_id: u32) -> Option<(u64, u64)> {
   846	    None
   847	}
   848	
   849	#[cfg(not(nv_rs_edu_guest))]
   850	pub(crate) unsafe fn uvm_hw_map_range(
  1620	pub unsafe extern "C" fn nv_rs_rmapi_copy_fault(
  1621	    escape: u32,
  1622	    top: *mut u8,
  1623	    top_length: usize,
  1624	    output: bool,
  1625	) -> i32 {
  1626	    if top.is_null() || top_length > TOP_MAX {
  1627	        return EINVAL;
  1628	    }
  1629	    Node::copy_fault(escape, block(top, top_length), output)
  1630	}
  1631	
  1632	/// The file identified by `owner` was released: its clients are freed.
  1633	///
  1634	/// # Safety
  1635	/// `node` was initialized; the caller holds the node mutex.
  1636	#[no_mangle]
  1637	pub unsafe extern "C" fn nv_rs_rmapi_close(node: *mut Node, owner: u64) -> i32 {
  1638	    if !valid(node) {
  1639	        return EINVAL;
  1640	    }
  1641	    if owner == CLOSE_SHUTDOWN_OWNER {
  1642	        #[cfg(not(nv_rs_edu_guest))]
  1643	        {
  1644	            crate::gsp_bringup::teardown_all_gsp_sessions();
  1645	            (&mut *ptr::addr_of_mut!(LIVE_ENGINES)).clear_and_free();
  1646	            RMAPI_NODE_PTR = ptr::null_mut();
  1647	        }
  1648	        ptr::drop_in_place(node);
  1649	        return 0;
  1650	    }
  1651	    #[cfg(not(nv_rs_edu_guest))]
  1652	    {
  1653	        (&mut *node).close_full(&mut KernelOs, &mut *ptr::addr_of_mut!(LIVE_ENGINES), owner) as i32
  1654	    }
  1655	    #[cfg(nv_rs_edu_guest)]
  1656	    {
  1657	        (&mut *node).close_with(&mut KernelOs, owner) as i32
  1658	    }
  1659	}
  1815	            None => false,
  1816	        }
  1817	    }
  1818	    #[cfg(nv_rs_edu_guest)]
  1819	    {
  1820	        let _ = gsp_abi_ver;
  1821	        true
  1822	    }
  1823	}
  1824	
  1825	/// A file of the device node `minor` was released; with the last one the GPU is detached
  1826	/// and the devices bound to it are freed. Returns the number of devices freed.
  1827	///
  1828	/// # Safety
  1829	/// As for `nv_rs_rmapi_gpu_open`.
  1830	#[no_mangle]
  1831	pub unsafe extern "C" fn nv_rs_rmapi_gpu_release(node: *mut Node, minor: u32) -> i32 {
  1832	    if !valid(node) {
  1833	        return EINVAL;
  1834	    }
  1835	    let freed = (&mut *node).gpu_release_with(&mut KernelOs, minor) as i32;
  1836	    #[cfg(not(nv_rs_edu_guest))]
  1837	    if let Some(gpu_id) = (&*node).gpus.gpu_id_of_minor(minor) {
  1838	        // The C caller holds nv_rs_rmapi_lock; exact GPU id (Codex round 47, M5).
  1839	        if freed > 0 && crate::gsp_bringup::has_session_for(gpu_id) {
  1840	            crate::gsp_bringup::teardown_gsp_rm_locked(gpu_id);
  1841	        }
  1842	    }
  1843	    freed
  1844	}
  1845	
  1846	/// The NV status of `NV_ESC_REGISTER_FD` for a calling file and the file its descriptor
  1847	/// names (`target_control`: it is a control file of this driver).
  1848	#[no_mangle]
  1849	pub extern "C" fn nv_rs_rmapi_register_fd(
  1850	    caller_registered: bool,
src/nvidia/kernel/gsp_bringup.rs:1869:pub fn run_gsp_live_session(pci: *mut c_void) {
src/nvidia/kernel/gsp_bringup.rs:1871:        fn nv_rs_runtime_park(pci: *mut c_void);
src/nvidia/kernel/gsp_bringup.rs:1894:    unsafe { nv_rs_runtime_park(pci) };
src/nvidia/kernel/rmapi_node.rs:1831:pub unsafe extern "C" fn nv_rs_rmapi_gpu_release(node: *mut Node, minor: u32) -> i32 {
src/nvidia/kernel/adapter_start.rs:1734:                    crate::gsp_bringup::run_gsp_live_session(lease.pci_token());
kernel-open/nvidia/gpu_owner.c:261:void nv_rs_runtime_park(struct nv_rs_pci *pci)
kernel-open/nvidia/rmapi_node.c:72:extern int nv_rs_rmapi_gpu_release(void *node, u32 minor);
kernel-open/nvidia/rmapi_node.c:1154:        nv_rs_rmapi_gpu_release(nv_rs_rmapi_state, context->gpu);
kernel-open/nvidia/rmapi_node.c:1848:        nv_rs_rmapi_gpu_release(nv_rs_rmapi_state, (u32)minor);

 succeeded in 25752ms:
/mnt/6tb/daraskDSH/plugins/hy-mt3/ortenzya/llama.cpp/ui/apps/chat/AGENTS.md
/mnt/6tb/daraskDSH/plugins/hy-mt3/ortenzya/llama.cpp/ui/apps/chat/src/lib/components/app/content/MarkdownEditor/AGENTS.md
/mnt/6tb/daraskDSH/plugins/hy-mt3/ortenzya/llama.cpp/AGENTS.md
/mnt/6tb/daraskDSH/datasets/concept/manga_lora/assignments/results/parallel_20261104/general/AGENTS.md
/mnt/6tb/daraskDSH/datasets/concept/manga_lora/AGENTS.md
/mnt/6tb/daraskDSH/datasets/concept/manga_lora/reject/muse_workspace_20261104/AGENTS.md
/mnt/6tb/daraskDSH/harness/runtime/ortenzya-build/llama.cpp/ui/apps/chat/AGENTS.md
/mnt/6tb/daraskDSH/harness/runtime/ortenzya-build/llama.cpp/ui/apps/chat/src/lib/components/app/content/MarkdownEditor/AGENTS.md
/mnt/6tb/daraskDSH/harness/runtime/ortenzya-build/llama.cpp/AGENTS.md
/mnt/6tb/daraskDSH/harness/runtime/basalt/AGENTS.md
/mnt/6tb/daraskDSH/harness/runtime/ComfyUI/comfy/model_sampling.py
/mnt/6tb/daraskDSH/harness/runtime/ComfyUI/AGENTS.md
/tmp/wedding-ui-9bb-tree-gqg3rb3e/AGENTS.md
/tmp/wedding-ui-715-tree-5u49ecn9/AGENTS.md
/tmp/wedding-ui-285-tree-b7gwi9vn/AGENTS.md
/tmp/claude-1000/-mnt-6tb-nvdriver/1a833801-850e-4e84-ae13-d90ee6f3a96a/scratchpad/ext/basalt/AGENTS.md
/tmp/claude-1000/-mnt-6tb-nvdriver/1a833801-850e-4e84-ae13-d90ee6f3a96a/scratchpad/ext/ComfyUI-piFlow/piflow_scheduler.py
/home/darask/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/flate2-1.1.11/AGENTS.md
/home/darask/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/zerocopy-0.8.60/AGENTS.md
/home/darask/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/zerocopy-0.8.63/AGENTS.md
/home/darask/src/nvdriver/AGENTS.md
/home/darask/.local/share/Trash/files/asu_heno_shirube/AGENTS.md
/home/darask/.local/share/Trash/files/asu_heno_shirube/.tools/audio_gen/ACE-Step-1.5/AGENTS.md
/home/darask/.local/share/Trash/files/asu_heno_shirube/.tools/h3/venv/lib/python3.12/site-packages/include/cudnn_frontend/AGENTS.md
/home/darask/.local/share/Trash/files/novel-butler/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch89_checkpoint/docs-before-b89/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch53_checkpoint/docs-before-b53/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch74_checkpoint/docs-before-b74/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch127_checkpoint/astra-push-contract/rev01/source-snapshots/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch127_checkpoint/docs-before-b127/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch80_checkpoint/docs-before-b80/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch121_checkpoint/docs-before-b121/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch124_checkpoint/docs-before-b124/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch108_checkpoint/docs-before-b108/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch63_checkpoint/docs-before-b63/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch64_checkpoint/docs-before-b64/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch69_checkpoint/docs-before-b69/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch106_checkpoint/docs-before-b106/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch112_checkpoint/docs-before-b112/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch59_checkpoint/docs-before-b59/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch84_checkpoint/docs-before-b84/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch136_checkpoint/docs-before-b136/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch136_checkpoint/astra-final-review/rev01/snapshots/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch136_checkpoint/sol-docs-review/rev01/history/docs-before/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch136_checkpoint/sol-docs-review/rev01/snapshots/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch94_checkpoint/docs-before-b94/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch72_checkpoint/docs-before-b72/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch98_checkpoint/docs-before-b98/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch129_checkpoint/astra-final-review/rev01/snapshots/docs/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch129_checkpoint/docs-before-b129/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch129_checkpoint/sol-docs-review/rev01/snapshots/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch92_checkpoint/docs-before-b92/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch117_checkpoint/docs-before-b117/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch105_checkpoint/docs-before-b105/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch68_checkpoint/docs-before-b68/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch101_checkpoint/docs-before-b101/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch101_checkpoint/astra-validation/initial-contract-review-rev01/snapshot/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch133_checkpoint/docs-before-b133/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch133_checkpoint/astra-final-review/rev01/snapshots/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch133_checkpoint/astra-final-review/work/snapshots/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch133_checkpoint/sol-docs-review/rev01/snapshots/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch133_checkpoint/sol-docs-review/rev01/before-correction/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch133_checkpoint/sol-docs-review/rev01/before/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch133_checkpoint/root-docs-history/rev01/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch109_checkpoint/docs-before-b109/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch81_checkpoint/docs-before-b81/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch95_checkpoint/docs-before-b95/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch128_checkpoint/docs-before-b128/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch128_checkpoint/astra-mode-contract/rev01/snapshots/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch128_checkpoint/astra-final-review/rev01/snapshots/docs/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch93_checkpoint/docs-before-b93/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch96_checkpoint/docs-before-b96/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch134_checkpoint/docs-before-b134/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch134_checkpoint/astra-final-review/rev01/snapshots/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch134_checkpoint/sol-docs-review/rev01/snapshots/current/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch134_checkpoint/sol-docs-review/rev01/snapshots/before/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch134_checkpoint/sol-docs-review/work/final-input01/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch122_checkpoint/docs-before-b122/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch71_checkpoint/docs-before-b71/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch123_checkpoint/docs-before-b123/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch83_checkpoint/docs-before-b83/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch82_checkpoint/docs-before-b82/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch62_checkpoint/docs-before-b62/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch55_checkpoint/docs-before-b55/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch116_checkpoint/docs-before-b116/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_dispatch_20261020/execution/sources-before-goal20261021-progress05/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_dispatch_20261020/execution/sources-before-goal20261024-checkpoint25/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_dispatch_20261020/execution/sources-before-goal20261023-checkpoint15/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_dispatch_20261020/execution/sources-before-goal20261024-checkpoint20/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_dispatch_20261020/execution/sources-before-goal20261021-progress02/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_dispatch_20261020/execution/sources-before-goal20261023-checkpoint14/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_dispatch_20261020/execution/sources-before-goal20261021-progress04/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_dispatch_20261020/execution/sources-before-goal20261024-checkpoint18/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_dispatch_20261020/execution/sources-before-goal20261021-progress09/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_dispatch_20261020/execution/sources-before-goal20261024-checkpoint28/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_dispatch_20261020/execution/sources-before-goal20261024-checkpoint21/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_dispatch_20261020/execution/sources-before-goal20261024-checkpoint32/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_dispatch_20261020/execution/sources-before-goal20261024-checkpoint40/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_dispatch_20261020/execution/sources-before-goal20261021-progress03/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_dispatch_20261020/execution/sources-before-goal20261024-checkpoint37/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_dispatch_20261020/execution/sources-before-goal20261021-progress10/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_dispatch_20261020/execution/sources-before-goal20261023-checkpoint12/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_dispatch_20261020/execution/sources-before-goal20261024-checkpoint26/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_dispatch_20261020/execution/sources-before-goal20261024-checkpoint16/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_dispatch_20261020/execution/sources-before-goal20261024-checkpoint35/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_dispatch_20261020/execution/sources-before-goal20261024-checkpoint30/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_dispatch_20261020/execution/sources-before-goal20261024-checkpoint33/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_dispatch_20261020/execution/sources-before-goal20261024-checkpoint23/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_dispatch_20261020/execution/sources-before-goal20261024-checkpoint38/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_dispatch_20261020/execution/sources-before-goal20261024-checkpoint19/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_dispatch_20261020/execution/sources-before-goal20261021-progress06/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_dispatch_20261020/execution/sources-before-goal20261024-checkpoint27/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_dispatch_20261020/execution/sources-before-goal20261024-checkpoint34/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_dispatch_20261020/execution/sources-before-goal20261024-checkpoint36/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_dispatch_20261020/execution/sources-before-goal20261021-progress08/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_dispatch_20261020/execution/sources-before-goal20261021-progress07/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_dispatch_20261020/execution/sources-before-goal20261024-checkpoint39/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_dispatch_20261020/execution/sources-before-goal20261021-progress11/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_dispatch_20261020/execution/sources-before-goal20261025-checkpoint42/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_dispatch_20261020/execution/sources-before-goal20261021/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_dispatch_20261020/execution/sources-before-goal20261024-checkpoint31/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_dispatch_20261020/execution/sources-before-goal20261024-checkpoint24/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_dispatch_20261020/execution/sources-before-goal20261024-checkpoint17/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_dispatch_20261020/execution/sources-before-goal20261024-checkpoint29/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_dispatch_20261020/execution/sources-before-goal20261024-checkpoint22/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_dispatch_20261020/execution/sources-before-goal20261023-checkpoint13/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch111_checkpoint/docs-before-b111/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch66_checkpoint/docs-before-b66/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch76_checkpoint/docs-before-b76/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch77_checkpoint/docs-before-b77/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch135_checkpoint/docs-before-b135/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch135_checkpoint/astra-final-review/rev01/snapshots/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch135_checkpoint/sol-docs-review/rev01/snapshots/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch120_checkpoint/docs-before-b120/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch58_checkpoint/sol-integration/sources/repository/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch58_checkpoint/docs-before-b58/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch56_checkpoint/docs-before-b56/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch51_checkpoint/docs-before-b51/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch126_checkpoint/docs-before-b126/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch85_checkpoint/docs-before-b85/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch113_checkpoint/docs-before-b113/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch70_checkpoint/docs-before-b70/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch54_checkpoint/docs-before-b54/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch130_checkpoint/astra-array-contract/rev01/snapshots/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch130_checkpoint/astra-final-review/rev01/snapshots/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch130_checkpoint/astra-final-review/work/verified/snapshots/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch130_checkpoint/docs-before-b130/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch130_checkpoint/sol-docs-review/rev01/snapshots/AGENTS.md
/home/darask/.local/share/Trash/files/Documents/Codex/2026-11-22/github-https-github-githubassets-com-assets/work/totalwararena-godot-offline-restore/tools/drafts/parallel_batch79_checkpoint/docs-before-b79/AGENTS.md

exec
/bin/bash -c "nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '1560,1655p;1815,1898p;3350,3384p'; nl -ba src/nvidia/kernel/adapter_start.rs | sed -n '1680,1744p'; cat AGENTS.md 2>/dev/null | head -100" in /mnt/6tb/nvdriver
 succeeded in 0ms:
  1560	            let raw = self.workspace;
  1561	            self.workspace = ptr::null_mut();
  1562	            let _ = unsafe { nv_rs_clock_store_free(raw.cast()) };
  1563	        }
  1564	        self.active = false;
  1565	        self.gpu_id = 0;
  1566	        self.pci = ptr::null_mut();
  1567	    }
  1568	}
  1569	
  1570	struct GspSessionPool {
  1571	    sessions: [LiveGspSession; MAX_GSP_SESSIONS],
  1572	}
  1573	
  1574	impl GspSessionPool {
  1575	    const fn new() -> Self {
  1576	        Self {
  1577	            sessions: [const { LiveGspSession::empty() }; MAX_GSP_SESSIONS],
  1578	        }
  1579	    }
  1580	
  1581	    /// Teardown lookup: the session of exactly `gpu_id`; `0` is a real GPU id here, never a
  1582	    /// wildcard (Codex round 47, M5).
  1583	    fn exact_mut(&mut self, gpu_id: u32) -> Option<&mut LiveGspSession> {
  1584	        self.sessions
  1585	            .iter_mut()
  1586	            .find(|s| s.active && s.gpu_id == gpu_id)
  1587	    }
  1588	
  1589	    /// Forwarding lookup (`0` = "the only live GPU"); never used to tear a session down.
  1590	    fn by_gpu_mut(&mut self, gpu_id: u32) -> Option<&mut LiveGspSession> {
  1591	        if gpu_id == 0 {
  1592	            // "Any GPU" is only unambiguous with exactly one live session; forwarding an RM
  1593	            // call to the wrong GPU is worse than not forwarding it (Codex round 10, J5, until
  1594	            // calls are routed by the GPU that owns their objects).
  1595	            if self.sessions.iter().filter(|s| s.active).count() != 1 {
  1596	                return None;
  1597	            }
  1598	            self.sessions.iter_mut().find(|s| s.active)
  1599	        } else {
  1600	            self.sessions
  1601	                .iter_mut()
  1602	                .find(|s| s.active && s.gpu_id == gpu_id)
  1603	        }
  1604	    }
  1605	
  1606	    fn any_active(&self) -> bool {
  1607	        self.sessions.iter().any(|s| s.active)
  1608	    }
  1609	
  1610	    fn has_active(&self, gpu_id: u32) -> bool {
  1611	        self.sessions
  1612	            .iter()
  1613	            .any(|s| s.active && (gpu_id == 0 || s.gpu_id == gpu_id))
  1614	    }
  1615	
  1616	    /// Exact lookup: unlike [`Self::has_active`], `0` is a real GPU id and not a wildcard.
  1617	    fn has_session(&self, gpu_id: u32) -> bool {
  1618	        self.sessions.iter().any(|s| s.active && s.gpu_id == gpu_id)
  1619	    }
  1620	
  1621	    #[inline(never)]
  1622	    #[allow(clippy::too_many_arguments)]
  1623	    fn install(
  1624	        &mut self,
  1625	        gpu_id: u32,
  1626	        pci: *mut c_void,
  1627	        family: ArchFamily,
  1628	        indices: RingIndices,
  1629	        mut dma: LinuxDma,
  1630	        wpr_dma: DmaBuffer,
  1631	        cmdq_dma: DmaBuffer,
  1632	        msgq_dma: DmaBuffer,
  1633	        mut workspace: HeapWorkspace,
  1634	    ) -> Result<(), i32> {
  1635	        if let Some(existing) = self
  1636	            .sessions
  1637	            .iter_mut()
  1638	            .find(|s| s.active && s.gpu_id == gpu_id)
  1639	        {
  1640	            existing.teardown();
  1641	        }
  1642	        let Some(slot) = self.sessions.iter_mut().find(|s| !s.active) else {
  1643	            // No slot will take these buffers. The GPU has already booted, so its GSP is
  1644	            // running with these addresses: stop it first, exactly as the non-install path
  1645	            // does. `DmaBuffer` has no `Drop`, so whatever cannot be released safely is
  1646	            // leaked deliberately rather than freed under a live engine.
  1647	            let engine_stopped = if pci.is_null() || !reset_gsp_falcon_applies_to(family) {
  1648	                false
  1649	            } else {
  1650	                let mut host = GspPciHost {
  1651	                    pci,
  1652	                    reg_save_area: [0; 8],
  1653	                    queue: None,
  1654	                };
  1655	                reset_gsp_falcon(&mut host).is_ok()
  1815	        None => {
  1816	            let _ = ws.into_raw();
  1817	            mem::forget(dma);
  1818	        }
  1819	    }
  1820	}
  1821	
  1822	/// Returns `true` if `gpu_id` (or any GPU when `gpu_id == 0`) has an active live GSP-RM RPC session.
  1823	pub fn has_active_session(gpu_id: u32) -> bool {
  1824	    unsafe { (*ptr::addr_of!(GSP_SESSIONS)).has_active(gpu_id) }
  1825	}
  1826	
  1827	/// Returns `true` if `gpu_id` (exact match, `0` included) has an active live GSP-RM
  1828	/// session. `nv_rs_gpu_first_open` uses it to reuse a session instead of booting GSP a
  1829	/// second time for a GPU that already owns one.
  1830	pub fn has_session_for(gpu_id: u32) -> bool {
  1831	    unsafe { (*ptr::addr_of!(GSP_SESSIONS)).has_session(gpu_id) }
  1832	}
  1833	
  1834	/// Returns `true` if any Turing–Blackwell GPU has an active live GSP-RM RPC session.
  1835	pub fn any_active_session() -> bool {
  1836	    unsafe { (*ptr::addr_of!(GSP_SESSIONS)).any_active() }
  1837	}
  1838	
  1839	/// Sends `UNLOADING_GUEST_DRIVER` (`0x2f`) and tears down the live GSP-RM session of exactly
  1840	/// `gpu_id`, taking the forwarding lock (`nv_rs_rmapi_lock`) for it. Lock order: a caller may
  1841	/// hold the RM API lock, never `nv_rs_rmapi_lock` (use [`teardown_gsp_rm_locked`] then).
  1842	#[inline(never)]
  1843	pub fn teardown_gsp_rm(gpu_id: u32) {
  1844	    let _publish = SessionPublishGuard::acquire();
  1845	    unsafe { teardown_gsp_rm_locked(gpu_id) };
  1846	}
  1847	
  1848	/// As [`teardown_gsp_rm`], for a caller that already holds `nv_rs_rmapi_lock` (RM API node
  1849	/// release, the publish guard of `run_gsp_live_session`). Forwarding reads the pool under the
  1850	/// same lock, so no forwarded call can hold the session's DMA context while it goes, and the
  1851	/// lookup is exact: GPU id 0 is not a wildcard for teardown (Codex round 47, M5).
  1852	///
  1853	/// # Safety
  1854	/// The caller holds `nv_rs_rmapi_lock` (checked with lockdep / a warning in the kernel).
  1855	#[inline(never)]
  1856	pub unsafe fn teardown_gsp_rm_locked(gpu_id: u32) {
  1857	    unsafe { nv_rs_rmapi_session_assert_held() };
  1858	    let pool = unsafe { &mut *ptr::addr_of_mut!(GSP_SESSIONS) };
  1859	    if let Some(session) = pool.exact_mut(gpu_id) {
  1860	        session.teardown();
  1861	    }
  1862	}
  1863	
  1864	/// Keeps a live GSP-RM session (`bringup=9` / `runtime_engines=1`) for as long as the GPU's
  1865	/// runtime owner runs (Codex round 10, J3/J4): the first-open thread parks the way the GV100
  1866	/// runtime does, so the opening file succeeds instead of reading `-EIO`; a stop request (last
  1867	/// close, PCI removal, suspend) wakes it, and the session is withdrawn and torn down under
  1868	/// the forwarding lock. Returns when the session is gone.
  1869	pub fn run_gsp_live_session(pci: *mut c_void) {
  1870	    extern "C" {
  1871	        fn nv_rs_runtime_park(pci: *mut c_void);
  1872	        fn nv_rs_runtime_current_is_worker(pci: *mut c_void) -> bool;
  1873	        fn nv_rs_runtime_worker_parked(pci: *mut c_void) -> bool;
  1874	        fn nv_rs_rm_api_lock();
  1875	        fn nv_rs_rm_api_unlock();
  1876	    }
  1877	    let gpu_id = unsafe { nv_rs_pci_gpu_id(pci) };
  1878	    if !has_active_session(gpu_id) {
  1879	        return;
  1880	    }
  1881	    // Only the GPU's runtime worker parks (Codex round 46). A first-open on any other thread
  1882	    // (the diagnostic node) leaves a session a parked worker owns alone; one it installed
  1883	    // itself has no owner to keep it, so it is torn down again, as before level 9 existed.
  1884	    if !unsafe { nv_rs_runtime_current_is_worker(pci) } {
  1885	        if !unsafe { nv_rs_runtime_worker_parked(pci) } {
  1886	            teardown_gsp_rm(gpu_id);
  1887	        }
  1888	        return;
  1889	    }
  1890	    // `nv_rs_runtime_park` expects the RM API lock held: it drops it on the first park (so
  1891	    // other GPUs can initialize), completes GV100-only GR-reset/HSHUB requests with -ENOSYS,
  1892	    // and takes the lock back when stop is requested.
  1893	    unsafe { nv_rs_rm_api_lock() };
  1894	    unsafe { nv_rs_runtime_park(pci) };
  1895	    // Lock order rm_api -> nv_rs_rmapi_lock, as everywhere else.
  1896	    teardown_gsp_rm(gpu_id);
  1897	    unsafe { nv_rs_rm_api_unlock() };
  1898	}
  3350	    let family = boot_id.arch_family().ok_or(-95)?;
  3351	    if !family.uses_gsp_rm() {
  3352	        return Err(-95);
  3353	    }
  3354	    let fw_family = GspFirmwareChipFamily::from_boot_id(&boot_id);
  3355	    if fw_family == GspFirmwareChipFamily::Null {
  3356	        return Err(-95);
  3357	    }
  3358	    let pci = lease.pci_token();
  3359	    unsafe {
  3360	        nv_rs_bringup_note(pci, NOTE_GSP_FAMILY, fw_family as u32);
  3361	        nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 1);
  3362	    }
  3363	    // Preserve software-only no-write gate when bringup=0.
  3364	    if level == 0 {
  3365	        return Err(-95);
  3366	    }
  3367	
  3368	    // A live session already owns this GPU's GSP, so a second open of the node must reuse
  3369	    // it. Booting again would hand GSP a second set of payload addresses, and
  3370	    // `GspSessionPool::install` would then tear down (reset included) the session it had
  3371	    // just created, publishing a session whose engine is stopped.
  3372	    if level >= 9 && has_session_for(unsafe { nv_rs_pci_gpu_id(pci) }) {
  3373	        return Ok(());
  3374	    }
  3375	
  3376	    // R595 with no bootstrap for this chip: refuse before requesting (and discarding) a
  3377	    // 70+ MB firmware image, so the result is always -EOPNOTSUPP, never -ENOENT.
  3378	    if gsp_abi() == GspAbiVersion::R595
  3379	        && !r595_bootstrap_available(fw_family)
  3380	    {
  3381	        note_r595_exit(pci, 0, Err(-95));
  3382	        return Err(-95);
  3383	    }
  3384	    // R595: one boot at a time, and never for a GPU latched "reset required"; both are
  1680	        u64::from(fecs_size)
  1681	    } else {
  1682	        0x18_0000
  1683	    };
  1684	    unsafe {
  1685	        nv_rs_bringup_note(pci, NOTE_LEGACY_FECS_SZ, main_ctx_size as u32);
  1686	        nv_rs_bringup_note(pci, NOTE_LEGACY_STAGE, 2);
  1687	    }
  1688	
  1689	    drop(guard);
  1690	
  1691	    #[cfg(not(nv_rs_edu_guest))]
  1692	    if runtime {
  1693	        unsafe {
  1694	            crate::rmapi_node::activate_legacy_runtime(pci, profile, main_ctx_size);
  1695	        }
  1696	        unsafe { nv_rs_bringup_note(pci, NOTE_LEGACY_STAGE, 3) };
  1697	        return Ok(());
  1698	    }
  1699	
  1700	    if runtime {
  1701	        Ok(())
  1702	    } else {
  1703	        Err(-95)
  1704	    }
  1705	}
  1706	
  1707	/// # Safety
  1708	/// A published owner serializes device-node access against destruction of
  1709	/// the key storage. This entry runs in sleepable VFS context.
  1710	#[no_mangle]
  1711	pub unsafe extern "C" fn nv_rs_gpu_first_open(key: *const gpu_registry::Key) -> i32 {
  1712	    if key.is_null() || !(key as usize).is_multiple_of(core::mem::align_of::<gpu_registry::Key>()) {
  1713	        return -22;
  1714	    }
  1715	    let result: Result<(), i32> = (|| {
  1716	        let lease = gpu_registry::acquire(key.read())?;
  1717	        lease.with_open_power(|| {
  1718	            // Detect architecture from (PMC_BOOT_0, PMC_BOOT_42):
  1719	            // - Turing / Ampere / Ada / Hopper / Blackwell -> GSP-RM firmware loader & live RPC session.
  1720	            // - Maxwell (GM107-GM206) / Pascal (GP100-GP108) -> pre-GSP legacy_hal bring-up & runtime.
  1721	            // - Volta (GV100) -> existing pre-GSP faithful first-open path (100% unchanged).
  1722	            let boot = lease.boot()?;
  1723	            let boot_id = nv_rs_core::gpu::chip_arch::BootId::from_pmc_boot(boot.boot0, boot.boot42);
  1724	            if crate::gsp_bringup::is_gsp_rm_arch(&boot_id) {
  1725	                let runtime = unsafe { nv_rs_runtime_engines() };
  1726	                let level = if runtime {
  1727	                    9
  1728	                } else {
  1729	                    unsafe { nv_rs_bringup_level() }
  1730	                };
  1731	                let booted = crate::gsp_bringup::boot_gsp_rm(&lease, boot_id, level);
  1732	                // A kept live session parks this thread until the runtime owner stops it.
  1733	                if booted.is_ok() && level >= 9 {
  1734	                    crate::gsp_bringup::run_gsp_live_session(lease.pci_token());
  1735	                }
  1736	                return booted;
  1737	            }
  1738	            if let Some(legacy_profile) =
  1739	                nv_rs_core::gpu::legacy_hal::chip::profile_for_pmc_boot(boot.boot0, boot.boot42)
  1740	            {
  1741	                let runtime = unsafe { nv_rs_runtime_engines() };
  1742	                let level = if runtime {
  1743	                    9
  1744	                } else {
# nvidia-driver-rs: agent rules

These rules apply to every agent and subagent working in this directory. Put them in every subagent brief that could touch hardware, the original driver, or driver logic.

## Docs pointer map

- `docs/KERNEL_COMPAT.md` — kernel-version compat guards (read when a `kernel-open` build breaks on a removed kernel symbol or before adding a version guard).
- `docs/PARITY_AND_UNLOCKS.md` — parity/unlock status vs stock 580.178.04 (read before claiming any parity).

---

## 1. Exact-logic parity with the original 580.178.04 driver (7-step REA-first loop)

We are building a clean-room Rust driver that matches the **exact behavior** of NVIDIA 580.178.04 on GV100 (Tesla V100) and Maxwell–Blackwell — not approximations, guesses, or placeholder stubs.

### Mandatory 7-step development loop (never "guess -> try -> watch it break -> patch symptom")

1. **REA to map the architecture first:** Understand the subsystem's full call graph, object ownership, state machines, and lock hierarchy before writing any code.
2. **REA the exact algorithm step-by-step for each function:** Decompile/disassemble the original 580.178.04 function and its callees completely (struct layouts, field offsets, bitmasks, error ordering, hardware register sequences).
3. **Implement the full algorithm faithfully and verify offline first:** Match the derived algorithm exactly and verify bit-for-bit against Unicorn binary oracles (`tools/mock_gv100_diff.py`), unit/oracle tests, and QEMU guest tests before touching real hardware.
4. **Record canonical actions on the real card + real stock driver:** Capture baseline ioctl/RM/UVM transcripts and output digests for common workloads (open/close, alloc/free, H2D/D2H/D2D, kernel launch, streams/graphs/VMM, cuBLAS/cuBLASLt/cuFFT/cuRAND, multi-process).
5. **Replay those exact recorded actions against `nvidia_rs.ko`:** Run side-by-side (`tools/dual_gpu_parity.py --no-rebind` or disposable VFIO QEMU/KVM VMs via `tools/vm/run_vfio_guest.py`).
6. **For every failed or diverging scenario, REA what the original driver does differently:** Fix the root algorithm/architecture, never a one-off symptom.
7. **Keep all 8 V100s productive via VFIO VMs & `--no-rebind`:** All 8 Tesla V100s on `geodd03` sit in isolated single-device IOMMU groups (`40, 41, 76, 77, 129, 130, 165, 166` with `intel_iommu=on iommu=pt`), allowing parallel disposable QEMU/KVM VFIO VMs (`tools/vm/run_vfio_guest.py --bdf <bdf>`) so a kernel bug or hang costs a ~10-second VM restart instead of a bare-metal host reboot. Never rebind a GPU back to stock `nvidia.ko` after `nvidia_rs.ko` or `vfio-pci` has touched it unless explicitly required and verified clean.

1. **Plan with REA before implementing.**
   - Before writing or changing any RM control, RM class constructor/destructor, UVM ioctl, MMU/page-table format, FIFO/runlist/CCSR sequence, FECS/GPCCS/PMU/SEC2/ACR protocol, or GR context sequence, inspect the corresponding function(s) in the closed driver (`nv-kernel.o_binary`, `nvidia-uvm.ko`, `libcuda.so.580.178.04`) using the **REA MCP tools**.
   - Do **not** guess struct layouts, field offsets, bitfields, status codes, error ordering, or hardware register sequences.

2. **Use the full REA toolset — not only Ghidra pseudocode.**
   - Combine the right REA tools for the question:
     - `procedure_pseudo_code` for high-level control flow and status ordering.
     - `procedure_assembly` / `inspect_with_objdump` / `read_bytes` when calling conventions, exact immediates, bitmasks, shifts, or struct offsets matter.
     - `procedure_callees`, `procedure_callers`, `resolve_native_call_targets`, `xrefs`, `get_call_graph`, and `trace_call_path` to follow HAL/vtable dispatches and verify every side effect.
     - `trace_native_values` to track register/struct field values through functions.
     - `inspect_kernel_module`, `inspect_native_exports`, `inspect_binary_layout`, `search_bytes`, `search_strings` for module interfaces, tables, and firmware/netlist data.
     - `compare_functions` / `correlate_static_and_runtime` / `capture_process_scenario` (userspace only — never kprobes/mmiotrace on the loaded original driver) to cross-check static analysis with observed userspace behavior.
   - Treat the shared Ghidra project as **read-only**: never call `close_binary`, `reset_investigation`, or annotation-mutating tools.

3. **Verify exact logic after implementing.**
   - Cross-check every implemented handler, bit encoding, error status, and register write sequence directly against the REA decompile/disassembly of the original driver and, where available, against the original-instruction oracles (`oracle_tests`, `channel_oracle_tests`, `tools/check_*`).
   - Whenever a live hardware probe (`runtime_engines=1`) diverges or returns a non-zero RM/UVM status, immediately inspect the failing handler and its caller in REA before patching.
   - Keep evidence categories strictly separate in notes and reports (`[T]`/`[O]` observed original behavior, `[A]`/`[D]`/`[E]` static/emulated analysis, guest QEMU tests, replacement hardware execution).

4. **Validation gate.**
   - Always pass 30/30 `tools/validate_all.sh` (including `check_kernel_module.py`: 0 GOT relocations, 0 `memcpy`/`memset`/`memmove`, stack <= 1,024 bytes, no SIMD) on a quiet tree before any hardware run.

---

## 2. Machine safety rules (geodd03)

This machine (geodd03, eight Tesla V100s) is in a data center. A hang that needs a hard power cycle costs about four hours of human response time. These rules come from two incidents on 2026-11-18 and 2026-11-19 (details in `HANDOFF.md` and `reports/incident-2026-11-19-reboot-hang.md`).

### What went wrong

1. A PCI bus reset of one GPU (`echo 1 > /sys/bus/pci/devices/<bdf>/reset`) left the card un-posted. The original `nvidia` driver then failed its next first open and crashed in its own cleanup path, inside its kernel thread `nv_open_q`.
2. That thread died holding the driver's locks. Every later open of any `/dev/nvidia*` node, on all eight GPUs, blocked forever in uninterruptible sleep (state `D`).
3. A normal `sudo reboot` was then issued. systemd (PID 1) stopped responding seconds later, while it was stopping the login session that contained the stuck processes. It never stopped another unit, so the reboot never happened. sshd and cron kept running for 50 minutes, but new logins timed out. Only a power cycle recovered the machine.

The exact kernel wait PID 1 was stuck in is not known; nothing recorded its stack. A normal reboot did work the day before, when a user process (not the driver's kernel thread) had crashed. Do not rely on that.

### Never do these

- Never reset a GPU through sysfs (`.../reset`, `.../remove` + rescan) or with `setpci` bridge resets. The original driver cannot recover from it on this board.
- Never trace the original driver with `mmiotrace` across a workload. It oopses on page-crossing copies. Any mmiotrace needs the user's explicit confirmation.
- Never run `reboot`, `shutdown`, `systemctl reboot` or `poweroff` yourself. Rebooting is the user's decision. If you believe a reboot is needed, say so and give them the procedure below.
- Never run a hardware experiment whose failure mode is "the original driver cannot initialize this GPU afterwards" without first telling the user that the cost of failure is a reboot that may hang, and getting a yes for that specific experiment. The standing approval for bring-up levels on `0000:b3:00.0` does not cover this.

### Before any action that touches a GPU or the original driver

1. Check the driver is healthy: `cat /proc/sys/kernel/tainted` shows no new oops bit, and `ps -eo stat,comm | grep -E '^D.*(nv_open_q|nvidia)'` prints nothing.
2. If either check fails, stop all GPU work. Do not run `nvidia-smi`, CUDA programs, `tools/post_reboot.sh`, `tools/gpu_binding.py` or anything else that opens `/dev/nvidia*`: each one becomes another unkillable process. Report to the user.
3. Give every command that opens `/dev/nvidia*` its own short `timeout`, run it in the foreground, and check the result before the next step. A command that times out is a stop signal, not something to retry.
4. Bring-up levels: validate first (`tools/validate_all.sh`), run only through `BRINGUP=<n> sh tools/post_reboot.sh --first-open`, one GPU (`0000:b3:00.0`), baseline before and after. If a baseline fails, stop and report.

### If the original driver has oopsed or its opens hang

Tell the user plainly, and give them this. Do not run it yourself.

- A normal reboot may hang systemd. Use the kernel's emergency path instead, from a root shell that is **already open** (new SSH logins may time out):

  ```sh
  sudo sh tools/emergency_reboot.sh --confirm
  ```

  It asks the kernel to sync and remount filesystems read-only, then restarts immediately through `/proc/sysrq-trigger`, without going through systemd or the driver's shutdown hooks.
- Before rebooting, if there is time, save evidence for root-causing: `sudo sh tools/emergency_reboot.sh --capture` writes all task stacks and PID 1's stack to `reports/`.
- Keep one root shell open in a separate SSH session for the whole duration of any hardware experiment, so the emergency path stays reachable.
- After the machine is back: `sh tools/post_reboot.sh` (health check only), then continue.

### Machine hardening in place (configured 2026-11-19 with the user's approval)

These make a failure cheaper. They do not make the rules above optional.

- **Kernel oops now restarts the machine.** `/etc/sysctl.d/90-panic-on-oops.conf` sets `kernel.panic_on_oops=1` and `kernel.panic=30`. An oops in any driver, including `nvidia_rs` during the live smoke or a bring-up run, panics the kernel and the machine restarts by itself about 30 seconds later. Every session and agent on the machine is lost when that happens, so write results to disk as you go and keep `HANDOFF.md` current before each hardware run.
- **Hardware watchdog.** `ipmi_watchdog` is loaded at boot and systemd pets it (`/etc/systemd/system.conf.d/10-watchdog.conf`, `RuntimeWatchdogSec=10min`). If PID 1 hangs again, the BMC hard-resets the machine within 10 minutes. Check it with `sudo ipmitool mc watchdog get` ("Started/Running", action "Hard Reset").
- **Crash dumps.** `kdump-tools` is installed with `crashkernel=512M-:512M`; it is active only from the first boot after 2026-11-19 (`kdump-config show` says "ready to kdump"). Dumps land in `/var/crash`. Read the dump's `dmesg` before repeating whatever caused it.
- **BMC access.** `ipmitool` is installed. `sudo ipmitool chassis power reset` works from the machine itself even when systemd is hung. Power control from another host needs the BMC's network address and credentials, which only the user has.

Do not change, disarm or work around any of these. If one of them fires, the first job of the next session is to find out why (`/var/crash`, `journalctl -b -1`, `sudo ipmitool sel elist`) and record it in `HANDOFF.md` before any further hardware work.

exec
/bin/bash -c "cd /tmp/claude-1000/-mnt-6tb-nvdriver/1a833801-850e-4e84-ae13-d90ee6f3a96a/scratchpad/ext && ls && nl -ba ComfyUI-piFlow/piflow_scheduler.py | head -180 && find . -maxdepth 3 -type f | grep -Ei 'lakon|hyperdrive|noira|h3' | head -110; grep -A45 -n 'class ModelSamplingDiscreteFlow' /mnt/6tb/daraskDSH/harness/runtime/ComfyUI/comfy/model_sampling.py" in /mnt/6tb/nvdriver
 succeeded in 0ms:
ComfyUI-piFlow
NoiraDEVILNodes
b8
basalt
base_hdr.json
h8
hdr.json
     1	import torch
     2	
     3	
     4	def get_piflow_schedule(model_sampling, num_steps: int, min_raw_t: float, max_raw_t: float,
     5	                        final_step_size_scale: float) -> torch.Tensor:
     6	    raw_t = torch.linspace(
     7	        max_raw_t,
     8	        (max_raw_t - min_raw_t) * final_step_size_scale / (num_steps - 1 + final_step_size_scale) + min_raw_t,
     9	        num_steps)
    10	    # the model's own time shift maps raw t to sigma
    11	    sigmas = torch.tensor([model_sampling.percent_to_sigma(1.0 - t) for t in raw_t.tolist()])
    12	    return torch.cat([sigmas, sigmas.new_zeros(1)])
    13	
    14	
    15	class PiFlowScheduler:
    16	    @classmethod
    17	    def INPUT_TYPES(cls):
    18	        return {
    19	            "required": {
    20	                "model": ("MODEL",),
    21	                "steps": ("INT", {"default": 4, "min": 1, "max": 4096}),
    22	                "min_raw_t": ("FLOAT", {"default": 0.0, "min": 0.0, "max": 1.0, "step": 0.001}),
    23	                "max_raw_t": ("FLOAT", {"default": 1.0, "min": 0.0, "max": 1.0, "step": 0.001}),
    24	                "final_step_size_scale": ("FLOAT", {"default": 1.0, "min": 0.01, "max": 10.0, "step": 0.01}),
    25	            }
    26	        }
    27	
    28	    RETURN_TYPES = ("SIGMAS",)
    29	    FUNCTION = "get_sigmas"
    30	    CATEGORY = "LakonLab"
    31	
    32	    def get_sigmas(self, model, steps, min_raw_t, max_raw_t, final_step_size_scale):
    33	        # MiniMax H3 derives the audio sigmas from these video sigmas with its audio shift
    34	        model_sampling = model.get_model_object("model_sampling")
    35	        return (get_piflow_schedule(model_sampling, steps, min_raw_t, max_raw_t, final_step_size_scale),)
./NoiraDEVILNodes/workflows/NoiraDEVILNodes_V4_098_int8_api.json
./NoiraDEVILNodes/workflows/NoiraDEVILNodes_V4_098_int8.json
./NoiraDEVILNodes/workflows/NoiraDEVILNodes_V105_098_pk9b.json
./NoiraDEVILNodes/workflows/NoiraDEVILNodes_V105_098_native.json
./NoiraDEVILNodes/workflows/NoiraDEVILNodes_V105_098_bf16_api.json
./NoiraDEVILNodes/workflows/NoiraDEVILNodes_V105_098_bf16.json
./NoiraDEVILNodes/source_manifest.json
./NoiraDEVILNodes/setup_dependencies.py
./NoiraDEVILNodes/requirements.txt
./NoiraDEVILNodes/pyproject.toml
./NoiraDEVILNodes/examples/demo-03.mp4
./NoiraDEVILNodes/examples/demo-02.mp4
./NoiraDEVILNodes/examples/README.md
./NoiraDEVILNodes/compatibility.json
./NoiraDEVILNodes/benchmarks/v91_original_1mp.json
./NoiraDEVILNodes/benchmarks/v105_local_pk9b_coffee_098.json
./NoiraDEVILNodes/benchmarks/v105_local_coffee_098.json
./NoiraDEVILNodes/assets/noiradevilnodes-wordmark.png
./NoiraDEVILNodes/assets/NoiraDEVIL.png
./NoiraDEVILNodes/__init__.py
./NoiraDEVILNodes/VALIDATION.md
./NoiraDEVILNodes/README.md
./NoiraDEVILNodes/NoiraDEVIL_H3_NativeCriticalPath_V74/__init__.py
./NoiraDEVILNodes/NoiraDEVIL_H3_HyperDriveV4/cache_core.py
./NoiraDEVILNodes/NoiraDEVIL_H3_HyperDriveV4/adaln_core.py
./NoiraDEVILNodes/NoiraDEVIL_H3_HyperDriveV4/adaln_cache.py
./NoiraDEVILNodes/NoiraDEVIL_H3_HyperDriveV4/__init__.py
./NoiraDEVILNodes/NoiraDEVIL_H3_HybridReserve_V105/ring.py
./NoiraDEVILNodes/NoiraDEVIL_H3_HybridReserve_V105/owned.py
./NoiraDEVILNodes/NoiraDEVIL_H3_HybridReserve_V105/evict.py
./NoiraDEVILNodes/NoiraDEVIL_H3_HybridReserve_V105/admission.py
./NoiraDEVILNodes/NoiraDEVIL_H3_HybridReserve_V105/__init__.py
./NoiraDEVILNodes/NoiraDEVIL_H3_ExactAdaLN/cache_core.py
./NoiraDEVILNodes/NoiraDEVIL_H3_ExactAdaLN/__init__.py
./NoiraDEVILNodes/NoiraDEVIL_H3_AutoRunID/__init__.py
./NoiraDEVILNodes/NoiraDEVIL_H3_AdaLNPinRetirement_V75/__init__.py
./NoiraDEVILNodes/LICENSE
./NoiraDEVILNodes/INSTALL.md
./NoiraDEVILNodes/CREDITS.md
./NoiraDEVILNodes/.gitignore
./NoiraDEVILNodes/.gitattributes
./NoiraDEVILNodes/.git/index
./NoiraDEVILNodes/.git/config
./NoiraDEVILNodes/.git/HEAD
./NoiraDEVILNodes/.git/packed-refs
./NoiraDEVILNodes/.git/shallow
./NoiraDEVILNodes/.git/description
./ComfyUI-piFlow/workflows/pi-H3-1_5.json
./ComfyUI-piFlow/workflows/pi-H3-1_5-Spark-SM89.json
./ComfyUI-piFlow/workflows/pi-H3-1_5-Spark-SM86.json
./ComfyUI-piFlow/workflows/pi-H3-1_5-Spark-SM120.json
./ComfyUI-piFlow/workflows/pi-H3-1_5-KJ-Sol.json
./ComfyUI-piFlow/workflows/pi-H3-1_5-DWD.json
./ComfyUI-piFlow/workflows/pi-H3-1_5-DWD-Spark-SM89.json
./ComfyUI-piFlow/workflows/pi-H3-1_5-DWD-Spark-SM86.json
./ComfyUI-piFlow/workflows/pi-H3-1_5-DWD-Spark-SM120.json
./ComfyUI-piFlow/workflows/pi-H3-1_5-DWD-KJ-Sol.json
./ComfyUI-piFlow/tools/convert_minimax_h3_adapter_int8_convrot.py
./ComfyUI-piFlow/lakonlab_loaders.py
./ComfyUI-piFlow/docs/piH3.md
294:class ModelSamplingDiscreteFlow(torch.nn.Module):
295-    def __init__(self, model_config=None):
296-        super().__init__()
297-        if model_config is not None:
298-            sampling_settings = model_config.sampling_settings
299-        else:
300-            sampling_settings = {}
301-
302-        self.set_noise_scale(sampling_settings.get("noise_scale", 1.0))
303-        self.set_parameters(
304-            shift=sampling_settings.get("shift", 1.0),
305-            multiplier=sampling_settings.get("multiplier", 1000),
306-        )
307-
308-    def set_parameters(self, shift=1.0, timesteps=1000, multiplier=1000):
309-        self.shift = shift
310-        self.multiplier = multiplier
311-        ts = self.sigma((torch.arange(1, timesteps + 1, 1) / timesteps) * multiplier)
312-        self.register_buffer('sigmas', ts)
313-
314-    def set_noise_scale(self, noise_scale):
315-        self.noise_scale = float(noise_scale)
316-
317-    @property
318-    def sigma_min(self):
319-        return self.sigmas[0]
320-
321-    @property
322-    def sigma_max(self):
323-        return self.sigmas[-1]
324-
325-    def timestep(self, sigma):
326-        return sigma * self.multiplier
327-
328-    def sigma(self, timestep):
329-        return time_snr_shift(self.shift, timestep / self.multiplier)
330-
331-    def percent_to_sigma(self, percent):
332-        if percent <= 0.0:
333-            return 1.0
334-        if percent >= 1.0:
335-            return 0.0
336-        return time_snr_shift(self.shift, 1.0 - percent)
337-
338-class ModelSamplingAV(ModelSamplingDiscreteFlow):
339-    """Flow sampling for packed audio-video latents whose audio stream has its own flow shift.

exec
/bin/bash -c "nl -ba kernel-open/nvidia/gpu_owner.c | sed -n '160,285p'; grep -nE 'nv_rs_rmapi_close\\(|shutdown|runtime_stop|runtime_start' kernel-open/nvidia/rmapi_node.c; grep -RnE 'fn deactivate_gpu\\(|fn gpu_release_with\\(' --include='*.rs' . | head -30" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   160	static DEFINE_MUTEX(runtime_owner_lock);
   161	static struct nv_rs_gpu_owner *nv_rs_runtime_owners[NV_RS_MAX_RUNTIME_OWNERS];
   162	
   163	u32 nv_rs_pci_gpu_id(struct nv_rs_pci *pci)
   164	{
   165	    struct device *device = pci ? nv_rs_pci_device(pci) : NULL;
   166	    struct pci_dev *pdev;
   167	    if (!device)
   168	        return U32_MAX;
   169	    pdev = to_pci_dev(device);
   170	    return (((u32)pci_domain_nr(pdev->bus) & 0xffffu) << 16) |
   171	           ((u32)pdev->bus->number << 8) |
   172	           (u32)PCI_SLOT(pdev->devfn);
   173	}
   174	
   175	static int runtime_kthread_fn(void *data)
   176	{
   177	    struct nv_rs_gpu_owner *owner = data;
   178	    int err;
   179	    WRITE_ONCE(owner->runtime_task, current);
   180	    err = nv_rs_gpu_first_open(&owner->key);
   181	    WRITE_ONCE(owner->runtime_task, NULL);
   182	    int i;
   183	    if (!owner->runtime_parked) {
   184	        owner->runtime_error = err ? err : -EIO;
   185	        complete(&owner->runtime_ready);
   186	    }
   187	    mutex_lock(&runtime_owner_lock);
   188	    for (i = 0; i < NV_RS_MAX_RUNTIME_OWNERS; i++) {
   189	        if (nv_rs_runtime_owners[i] == owner) {
   190	            nv_rs_runtime_owners[i] = NULL;
   191	            break;
   192	        }
   193	    }
   194	    mutex_unlock(&runtime_owner_lock);
   195	    complete(&owner->runtime_stopped);
   196	    return 0;
   197	}
   198	
   199	static struct nv_rs_gpu_owner *find_runtime_owner(struct nv_rs_pci *pci)
   200	{
   201	    struct nv_rs_gpu_owner *owner = NULL;
   202	    int i;
   203	    mutex_lock(&runtime_owner_lock);
   204	    for (i = 0; i < NV_RS_MAX_RUNTIME_OWNERS; i++) {
   205	        if (nv_rs_runtime_owners[i] && nv_rs_runtime_owners[i]->pci == pci) {
   206	            owner = nv_rs_runtime_owners[i];
   207	            break;
   208	        }
   209	    }
   210	    mutex_unlock(&runtime_owner_lock);
   211	    return owner;
   212	}
   213	
   214	int nv_rs_runtime_park_wait(struct nv_rs_pci *pci)
   215	{
   216	    struct nv_rs_gpu_owner *owner = find_runtime_owner(pci);
   217	    if (!owner)
   218	        return 0;
   219	    if (!owner->runtime_parked) {
   220	        owner->runtime_parked = true;
   221	        owner->runtime_error = 0;
   222	        /* Release the global RM API lock while parked so additional GPUs can initialize
   223	         * and run concurrently; re-acquire before teardown so ApiGuard stays balanced. */
   224	        nv_rs_rm_api_unlock();
   225	        complete(&owner->runtime_ready);
   226	    }
   227	    wait_event_timeout(owner->runtime_wq,
   228	                       READ_ONCE(owner->runtime_stop_req) ||
   229	                           READ_ONCE(owner->runtime_gr_reset_req) ||
   230	                           READ_ONCE(owner->runtime_hshub_req),
   231	                       msecs_to_jiffies(1000));
   232	    if (READ_ONCE(owner->runtime_gr_reset_req) && !READ_ONCE(owner->runtime_stop_req)) {
   233	        WRITE_ONCE(owner->runtime_gr_reset_req, false);
   234	        return 1;
   235	    }
   236	    if (READ_ONCE(owner->runtime_hshub_req) && !READ_ONCE(owner->runtime_stop_req)) {
   237	        WRITE_ONCE(owner->runtime_hshub_req, false);
   238	        return 3;
   239	    }
   240	    if (!READ_ONCE(owner->runtime_stop_req))
   241	        return 2;
   242	    nv_rs_rm_api_lock();
   243	    return 0;
   244	}
   245	
   246	/* Whether the calling thread is this GPU's runtime worker: only that thread may park a live
   247	 * GSP-RM session (a diagnostic first-open on another thread must not, Codex round 46). */
   248	bool nv_rs_runtime_current_is_worker(struct nv_rs_pci *pci)
   249	{
   250	    struct nv_rs_gpu_owner *owner = find_runtime_owner(pci);
   251	    return owner && READ_ONCE(owner->runtime_task) == current;
   252	}
   253	
   254	/* Whether this GPU's runtime worker is parked (it then owns any live session). */
   255	bool nv_rs_runtime_worker_parked(struct nv_rs_pci *pci)
   256	{
   257	    struct nv_rs_gpu_owner *owner = find_runtime_owner(pci);
   258	    return owner && READ_ONCE(owner->runtime_parked) && !READ_ONCE(owner->runtime_stop_req);
   259	}
   260	
   261	void nv_rs_runtime_park(struct nv_rs_pci *pci)
   262	{
   263	    int ev;
   264	    while ((ev = nv_rs_runtime_park_wait(pci)) != 0) {
   265	        if (ev == 1)
   266	            nv_rs_runtime_gr_reset_complete(pci, -ENOSYS);
   267	        else if (ev == 3)
   268	            nv_rs_runtime_hshub_complete(pci, -ENOSYS);
   269	    }
   270	}
   271	
   272	void nv_rs_runtime_hshub_get_args(struct nv_rs_pci *pci, u32 *out_cfg4)
   273	{
   274	    struct nv_rs_gpu_owner *owner = find_runtime_owner(pci);
   275	    if (!owner || !out_cfg4)
   276	        return;
   277	    out_cfg4[0] = owner->runtime_hshub_cfg[0];
   278	    out_cfg4[1] = owner->runtime_hshub_cfg[1];
   279	    out_cfg4[2] = owner->runtime_hshub_cfg[2];
   280	    out_cfg4[3] = owner->runtime_hshub_cfg[3];
   281	}
   282	
   283	void nv_rs_runtime_hshub_complete(struct nv_rs_pci *pci, int rc)
   284	{
   285	    struct nv_rs_gpu_owner *owner = find_runtime_owner(pci);
76:extern int nv_rs_rmapi_close(void *node, u64 owner);
1126:        result = nv_rs_gpu_owner_runtime_start(owner);
1151:    nv_rs_rmapi_close(nv_rs_rmapi_state, context->owner);
1784:        nv_rs_gpu_owner_runtime_stop(owner);
1823:        result = nv_rs_gpu_owner_runtime_start(owner);
1951:    nv_rs_rmapi_close(nv_rs_rmapi_state, U64_MAX);
./src/nvidia/kernel/rmapi_engine.rs:3847:    pub fn deactivate_gpu(&mut self, gpu_id: u32) {
./src/nvidia/src/rmapi/node.rs:1787:    pub fn gpu_release_with(&mut self, os: &mut dyn OsMemory, minor: u32) -> usize {

exec
/bin/bash -c "cd /tmp/claude-1000/-mnt-6tb-nvdriver/1a833801-850e-4e84-ae13-d90ee6f3a96a/scratchpad/ext && ls -lh *json && grep -nEi 'threshold|residual|temporal|eligible|warmup|step|cache' NoiraDEVILNodes/NoiraDEVIL_H3_HyperDriveV4/cache_core.py | tail -155; ls -l /mnt/6tb/daraskDSH/loras/h3/external; nl -ba src/nvidia/kernel/adapter_start.rs | sed -n '1682,1743p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
-rw-rw-r-- 1 darask darask 94K Dec  5 18:14 base_hdr.json
-rw-rw-r-- 1 darask darask 42K Dec  5 18:13 hdr.json
1:"""Schedule-local first-block residual cache with explicit tail dispatch."""
5:class ResidualState:
6:    def __init__(self, threshold, max_hits, temporal_guard):
7:        self.threshold=threshold
9:        self.temporal_guard=temporal_guard
17:    def decide(self, residual, eligible, segments, frames):
19:        if not eligible or previous is None or self.tail is None or self.consecutive>=self.max_hits:
21:        if previous.shape!=residual.shape or previous.dtype!=residual.dtype or previous.device!=residual.device:
27:        score=float(relative(residual,previous).item())
30:                local=float(relative(residual[start:end],previous[start:end]).item())
33:            if kind=="video" and self.temporal_guard and frames and (end-start)%frames==0:
34:                a=residual[start:end].reshape(frames,-1,residual.shape[-1])
39:        return math.isfinite(score) and score<=self.threshold,score
41:    def refresh(self,residual,first,output):
42:        self.previous=residual.detach()
50:def dispatch(blocks,h,run_group,state,eligible,segments,frames):
55:    residual=first-initial
57:    hit,score=state.decide(residual,eligible,segments,frames)
62:    state.refresh(residual,baseline,output)
total 2194672
-rw-rw-r-- 1 darask darask 1240538680 Dec  3 06:22 H3_VBVR_Pro-V2.safetensors
-rw-rw-r-- 1 darask darask  503383808 Dec  5 18:14 pi_h3_1_5_2step_adapter.safetensors
-rw-rw-r-- 1 darask darask  503383808 Dec  5 18:14 pi_h3_1_5_4step_adapter.safetensors
-rw-rw-r-- 1 darask darask      18106 Dec  5 18:14 pi_h3_LICENSE.md
nl: src/nvidia/kernel/adapter_start.rs: No such file or directory

exec
/bin/bash -c "cd /tmp/claude-1000/-mnt-6tb-nvdriver/1a833801-850e-4e84-ae13-d90ee6f3a96a/scratchpad/ext/ComfyUI-piFlow && grep -nEi 'half|swap|qkv|proj|adapter|split|set|alpha|scale' lakonlab_loaders.py | head -210 && grep -inE 'step|shift|scale|cfg|adapter' docs/piH3.md | head -90 && python3 -c \"import json; print([(n['type'],n.get('widgets_values')) for n in json.load(open('workflows/pi-H3-1_5.json'))['nodes'] if any(x in n['type'].lower() for x in ['flow','sampl','guid','lora','shift'])])\"" in /mnt/6tb/nvdriver
 succeeded in 0ms:
11:from comfy.utils import swap_scale_shift
17:    load_adapter_module,
18:    patch_model_with_adapter,
44:        # q/k/v for image stream packed into img_attn.qkv.weight
46:        qkv_img = f"{prefix_to}.img_attn.qkv.weight"
47:        key_map[f"{k_attn}to_q.weight"] = (qkv_img, (0, 0, hidden_size))
48:        key_map[f"{k_attn}to_k.weight"] = (qkv_img, (0, hidden_size, hidden_size))
49:        key_map[f"{k_attn}to_v.weight"] = (qkv_img, (0, hidden_size * 2, hidden_size))
51:        # q/k/v for text(additional) stream packed into txt_attn.qkv.weight
52:        qkv_txt = f"{prefix_to}.txt_attn.qkv.weight"
53:        key_map[f"{k_attn}add_q_proj.weight"] = (qkv_txt, (0, 0, hidden_size))
54:        key_map[f"{k_attn}add_k_proj.weight"] = (qkv_txt, (0, hidden_size, hidden_size))
55:        key_map[f"{k_attn}add_v_proj.weight"] = (qkv_txt, (0, hidden_size * 2, hidden_size))
59:            # attn proj
60:            "attn.to_out.0.weight": "img_attn.proj.weight",
61:            "attn.to_add_out.weight": "txt_attn.proj.weight",
83:        # Flux.2 diffusers already fuses (qkv + mlp_in) into one big mat:
84:        #   to_qkv_mlp_proj.weight [55296, 6144]  <->  comfy linear1.weight [55296, 6144]
86:        key_map[f"{prefix_from}.attn.to_qkv_mlp_proj.weight"] = f"{prefix_to}.linear1.weight"
111:        ("final_layer.linear.weight", "proj_out.weight"),
112:        ("final_layer.adaLN_modulation.1.weight", "norm_out.linear.weight", swap_scale_shift),
134:        # q/k/v packed into attn.qkv_proj.weight
135:        qkv = f"{prefix_to}.attn.qkv_proj.weight"
136:        key_map[f"{prefix_from}.attn.to_q.weight"] = (qkv, (0, 0, inner_dim))
137:        key_map[f"{prefix_from}.attn.to_k.weight"] = (qkv, (0, inner_dim, inner_dim))
138:        key_map[f"{prefix_from}.attn.to_v.weight"] = (qkv, (0, inner_dim * 2, inner_dim))
139:        # mlp.fc1 stores the two swiglu halves of ff.net.0.proj in swapped order
140:        key_map[f"{prefix_from}.ff.net.0.proj.weight"] = (f"{prefix_to}.mlp.fc1.weight", None, swap_scale_shift)
149:        "attn.to_out.0.weight": "attn.out_proj.weight",
154:        "adaln_proj.linear.weight": "adaln_proj.linear.weight",
155:        "adaln_proj.linear.bias": "adaln_proj.linear.bias",
156:        "adaln_proj.folded_bias": "adaln_proj.linear.bias",  # the pruned base checkpoint's name for the bias
170:        ("video_patch_proj.weight", "proj_in.weight"),
171:        ("video_patch_proj.bias", "proj_in.bias"),
172:        ("audio_patch_proj.weight", "audio_proj_in.weight"),
173:        ("audio_patch_proj.bias", "audio_proj_in.bias"),
174:        ("condition_proj.weight", "context_embedder.weight"),
175:        ("condition_proj.bias", "context_embedder.bias"),
179:        ("final_layer.adaln_proj.linear.weight", "norm_out.linear.weight"),
180:        ("final_layer.adaln_proj.linear.bias", "norm_out.linear.bias"),
181:        ("final_layer.adaln_proj.linear.bias", "norm_out.folded_bias"),
182:        ("final_layer.video_out.weight", "proj_out.weight"),
183:        ("final_layer.video_out.bias", "proj_out.bias"),
184:        ("final_layer.audio_out.weight", "audio_proj_out.weight"),
185:        ("final_layer.audio_out.bias", "audio_proj_out.bias"),
194:ADAPTER_KEY_RULES = {
210:    key_rule = ADAPTER_KEY_RULES.get(model.model_config.unet_config.get("image_model"))
253:    # 2) Import nodes as pkg submodule (so __package__ is set correctly)
305:                "adapter_name": (folder_paths.get_filename_list("loras"), {"default": None}),
306:                "adapter_strength": ("FLOAT", {"default": 1.0, "min": -100.0, "max": 100.0, "step": 0.01}),
315:    def load_piflow(self, model_name, weight_dtype, adapter_name=None, adapter_strength=1.0):
326:        if adapter_name is not None:
327:            adapter_path = folder_paths.get_full_path_or_raise("loras", adapter_name)
329:            adapter_path = None
332:            base_model_path, adapter_path,
333:            model_options=model_options, adapter_strength=adapter_strength,
350:                "adapter_name": (folder_paths.get_filename_list("loras"), {"default": None}),
351:                "adapter_strength": ("FLOAT", {"default": 1.0, "min": -100.0, "max": 100.0, "step": 0.01}),
360:    def load_asymflow(self, model_name, weight_dtype, adapter_name=None, adapter_strength=1.0):
371:        if adapter_name is not None:
372:            adapter_path = folder_paths.get_full_path_or_raise("loras", adapter_name)
374:            adapter_path = None
377:            base_model_path, adapter_path,
378:            model_options=model_options, adapter_strength=adapter_strength,
385:class LakonLabAdapterLoader:
392:                "adapter_name": (folder_paths.get_filename_list("loras"),),
393:                "adapter_strength": ("FLOAT", {"default": 1.0, "min": -100.0, "max": 100.0, "step": 0.01}),
398:    FUNCTION = "load_adapter"
402:    def load_adapter(self, model, adapter_name, adapter_strength):
404:        if image_model not in ADAPTER_KEY_RULES:
405:            raise ValueError("LakonLab adapters are not supported on {} models".format(image_model))
406:        key_mapping = ADAPTER_KEY_RULES[image_model](model.model.model_config.unet_config)
407:        adapter_path = folder_paths.get_full_path_or_raise("loras", adapter_name)
408:        adapter_sd = comfy.utils.load_torch_file(adapter_path)
409:        dwd_sd = {k: adapter_sd.pop(k) for k in list(adapter_sd) if k.startswith("dwd_")}
410:        model = patch_model_with_adapter(model, adapter_sd, key_mapping, adapter_strength)
414:            model = DWD_HEAD_PATCHES[image_model](model, dwd_sd, load_adapter_module)
432:    DESCRIPTION = ("The video pixels a LakonLab DWD adapter decoded at the last step of the sampling run that returned "
452:                    "adapter_name": (folder_paths.get_filename_list("loras"), {"default": None}),
453:                    "adapter_strength": ("FLOAT", {"default": 1.0, "min": -100.0, "max": 100.0, "step": 0.01}),
464:                adapter_name=None, adapter_strength=1.0):
467:            if adapter_name is not None:
468:                adapter_path = folder_paths.get_full_path_or_raise("loras", adapter_name)
470:                adapter_path = None
474:                base_model_path, adapter_path, adapter_strength=adapter_strength,
497:                    "adapter_name": (folder_paths.get_filename_list("loras"), {"default": None}),
498:                    "adapter_strength": ("FLOAT", {"default": 1.0, "min": -100.0, "max": 100.0, "step": 0.01}),
509:                adapter_name=None, adapter_strength=1.0):
512:            if adapter_name is not None:
513:                adapter_path = folder_paths.get_full_path_or_raise("loras", adapter_name)
515:                adapter_path = None
519:                base_model_path, adapter_path, adapter_strength=adapter_strength,
1:# pi-H3: Video Generation in 2–4 Steps Without a VAE Decoder
5:pi-H3 distills [MiniMax H3](https://www.minimax.io/blog/minimax-h3) into a 2- or 4-step generator of video with synchronized audio, and can predict the video frames directly without a VAE decoder. Read more in our [blog post](https://hanshengchen.com/blog/pi-h3/).
7:**pi-H3 1.5 update:** pi-H3 1.5 improves image-to-video consistency and slightly reduces flickering over pi-H3 1.0, thanks to updated pi-Flow v2 and DWD training. With the retuned pi-Flow v2, image-to-video results drift much less from the input image over the course of the video. For DWD, pi-H3 1.0 learned only from the native VAE decoder, which carried over its flicker; pi-H3 1.5 mitigates this by adding the experimental self-distillation from the [DWD paper](https://arxiv.org/abs/2611.22287). Overall quality is higher, but pi-H3 1.5 is more sensitive to the prompt. Detailed prompts in the [official MiniMax H3 format](https://huggingface.co/MiniMaxAI/MiniMax-H3#prompting-guidance) give the best results, while short or loosely formatted prompts can turn out worse than with pi-H3 1.0. pi-H3 1.5 also uses a simplified sampling schedule, `max_raw_t=1.0` and `final_step_size_scale=0.5` for both 2 and 4 steps.
9:**The workflows are updated for pi-H3 1.5. Please use the latest version.** The [pi-H3 1.0 workflows](#pi-h3-10-workflows) are kept in [workflows/legacy/pi-H3-1.0](../workflows/legacy/pi-H3-1.0) for the pi-H3 1.0 adapters only.
13:The pi-H3 DWD workflows are the fastest way to generate MiniMax H3 videos. End-to-end time at 2 steps (INT8 ConvRot) on an **unlocked RTX 3090** ([gpu-unlock](https://github.com/zagitta/gpu-unlock), recommended) with **CUDA 13**, with the models loaded and the prompt encoded:
42:pi-H3 1.5 provides 2-step and 4-step adapters. We recommend the DWD workflow, whose adapters predict the video frames directly at the last step, so the video skips the VAE decoder.
44:Please download the workflow below and drag it into ComfyUI to load it. Set `steps` on the `pi-H3 Adapter (2 or 4 steps)` node to switch between the 2-step and 4-step adapters.
61:[Spark-Attn](https://github.com/zechengtang/Spark-H3) is a block sparse attention method for MiniMax H3 that groups similar tokens into blocks and reweights the tokens it approximates. Of the three options, it keeps pi-H3 videos the closest to dense attention. The Spark-Attn workflows run its `MiniMax H3 Spark Attention` node in `speed` mode, so every step is sparse. The node is built for one GPU architecture, so use the workflow for your GPU.
93:pi-H3 DWD adapters
95:- Download [pi_h3_1_5_2step_dwd_adapter_int8_convrot.safetensors](https://huggingface.co/Lakonik/pi-H3/resolve/main/pi_h3_1_5_2step_dwd_adapter_int8_convrot.safetensors) and save it to 
96:<br>`models/loras/pi_h3_1_5_2step_dwd_adapter_int8_convrot.safetensors`
98:  Alternative fp16 version: [pi_h3_1_5_2step_dwd_adapter/diffusion_pytorch_model.safetensors](https://huggingface.co/Lakonik/pi-H3/resolve/main/pi_h3_1_5_2step_dwd_adapter/diffusion_pytorch_model.safetensors)
100:- Download [pi_h3_1_5_4step_dwd_adapter_int8_convrot.safetensors](https://huggingface.co/Lakonik/pi-H3/resolve/main/pi_h3_1_5_4step_dwd_adapter_int8_convrot.safetensors) and save it to 
101:<br>`models/loras/pi_h3_1_5_4step_dwd_adapter_int8_convrot.safetensors`
103:  Alternative fp16 version: [pi_h3_1_5_4step_dwd_adapter/diffusion_pytorch_model.safetensors](https://huggingface.co/Lakonik/pi-H3/resolve/main/pi_h3_1_5_4step_dwd_adapter/diffusion_pytorch_model.safetensors)
105:pi-H3 adapters for the workflow without DWD
107:- Download [pi_h3_1_5_2step_adapter/diffusion_pytorch_model.safetensors](https://huggingface.co/Lakonik/pi-H3/resolve/main/pi_h3_1_5_2step_adapter/diffusion_pytorch_model.safetensors) and save it to 
108:<br>`models/loras/pi_h3_1_5_2step_adapter.safetensors`
110:- Download [pi_h3_1_5_4step_adapter/diffusion_pytorch_model.safetensors](https://huggingface.co/Lakonik/pi-H3/resolve/main/pi_h3_1_5_4step_adapter/diffusion_pytorch_model.safetensors) and save it to 
111:<br>`models/loras/pi_h3_1_5_4step_adapter.safetensors`
128:### Sampler steps
130:`steps` on `pi-H3 Adapter (2 or 4 steps)` selects the 2-step or 4-step adapter. `pi-Flow Scheduler` uses `max_raw_t` 1.0 and `final_step_size_scale` 0.5 for both.
134:The pi-H3 1.0 workflows are in [workflows/legacy/pi-H3-1.0](../workflows/legacy/pi-H3-1.0). They use the pi-H3 1.0 adapters, linked in each workflow's note.
[('KSamplerSelect', ['euler']), ('pi-Flow Scheduler', [2, 0, 1.0, 0.5]), ('BasicGuider', None), ('SamplerCustomAdvanced', None), ('LoraLoaderModelOnly', ['your_h3_lora.safetensors', 1]), ('MiniMaxH3SigmaShift', [12, 3])]

exec
/bin/bash -c "nl -ba kernel-open/nvidia/rmapi_node.c | sed -n '1110,1178p;1710,1798p;1805,1872p;1890,1985p'; grep -rnE 'nv_rs_rmapi_(init|exit)\\(' --include='*.c' --include='*.rs' .; nl -ba src/nvidia/kernel/rmapi_engine.rs | sed -n '3825,3868p'" in /mnt/6tb/nvdriver
 succeeded in 96ms:
  1110	static int nv_rs_rmapi_gpu_open_file(struct inode *inode, struct file *file)
  1111	{
  1112	    /* misc_open left the miscdevice in private_data. */
  1113	    struct nv_rs_rmapi_gpu_node *node =
  1114	        container_of(file->private_data, struct nv_rs_rmapi_gpu_node, misc);
  1115	    int gpu = (int)(node - nv_rs_rmapi_gpu_nodes);
  1116	    struct nv_rs_rmapi_file *context = nv_rs_rmapi_context(gpu);
  1117	    struct nv_rs_gpu_owner *owner = NULL;
  1118	    int result;
  1119	    if (!context)
  1120	        return -ENOMEM;
  1121	    mutex_lock(&nv_rs_rmapi_lock);
  1122	    if (node->live)
  1123	        owner = node->owner;
  1124	    mutex_unlock(&nv_rs_rmapi_lock);
  1125	    if (owner && nv_rs_runtime_engines()) {
  1126	        result = nv_rs_gpu_owner_runtime_start(owner);
  1127	        if (result) {
  1128	            kfree(context);
  1129	            return result;
  1130	        }
  1131	    }
  1132	    mutex_lock(&nv_rs_rmapi_lock);
  1133	    result = node->live ? nv_rs_rmapi_gpu_open(nv_rs_rmapi_state, gpu) : -ENODEV;
  1134	    context->generation = node->generation;
  1135	    if (!result)
  1136	        nv_rs_rmapi_read_attach_registers(node, gpu);
  1137	    mutex_unlock(&nv_rs_rmapi_lock);
  1138	    if (result) {
  1139	        kfree(context);
  1140	        return result;
  1141	    }
  1142	    file->private_data = context;
  1143	    return nonseekable_open(inode, file);
  1144	}
  1145	
  1146	static int nv_rs_rmapi_release(struct inode *inode, struct file *file)
  1147	{
  1148	    struct nv_rs_rmapi_file *context = file->private_data;
  1149	    (void)inode;
  1150	    mutex_lock(&nv_rs_rmapi_lock);
  1151	    nv_rs_rmapi_close(nv_rs_rmapi_state, context->owner);
  1152	    if (context->gpu >= 0 && nv_rs_rmapi_gpu_nodes[context->gpu].live &&
  1153	        nv_rs_rmapi_gpu_nodes[context->gpu].generation == context->generation)
  1154	        nv_rs_rmapi_gpu_release(nv_rs_rmapi_state, context->gpu);
  1155	    /* No mapping of this file is left (a mapping holds the file): its context goes. */
  1156	    if (context->mapping.valid && !context->mapping.is_io && context->mapping.alloc)
  1157	        nv_rs_rmapi_alloc_put(context->mapping.alloc);
  1158	    mutex_unlock(&nv_rs_rmapi_lock);
  1159	    if (context->control)
  1160	        fput(context->control);
  1161	    kfree(context);
  1162	    /* Return pooled system pages to the OS after client teardown (both control-fd
  1163	     * and per-GPU device-fd closes run through here), outside nv_rs_rmapi_lock. */
  1164	    nv_rs_rmapi_trim_page_pools_on_client_close();
  1165	    return 0;
  1166	}
  1167	
  1168	/* nv_is_gpu_accessible of the original's open layer: the device nodes the calling process
  1169	 * holds open. Runs under the files lock (no sleeping), so it only collects the files'
  1170	 * (minor, generation) pairs; nv_rs_rmapi_gpu_access checks them under the node lock. */
  1171	struct nv_rs_rmapi_access { u32 seen; unsigned int generation[NV_RS_RMAPI_MAX_GPUS]; };
  1172	static int nv_rs_rmapi_match_gpu(const void *cookie, struct file *file, unsigned int fd)
  1173	{
  1174	    struct nv_rs_rmapi_access *access = (struct nv_rs_rmapi_access *)cookie;
  1175	    (void)fd;
  1176	    if (file->f_op == &nv_rs_rmapi_gpu_operations) {
  1177	        struct nv_rs_rmapi_file *context = file->private_data;
  1178	        /* private_data still holds the miscdevice while the open is in progress. */
  1710	    int minor;
  1711	    if (!nv_rs_rmapi_state)
  1712	        return -ENODEV;
  1713	    mutex_lock(&nv_rs_rmapi_lock);
  1714	    minor = nv_rs_rmapi_gpu_minor(nv_rs_rmapi_state, pci_domain_nr(pdev->bus),
  1715	                                  pdev->bus->number, PCI_SLOT(pdev->devfn));
  1716	    if (minor >= 0 && minor < NV_RS_RMAPI_MAX_GPUS && nv_rs_rmapi_gpu_nodes[minor].live) {
  1717	        nv_rs_rmapi_gpu_nodes[minor].read32 = read32;
  1718	        nv_rs_rmapi_gpu_nodes[minor].release = release;
  1719	        nv_rs_rmapi_gpu_nodes[minor].cookie = cookie;
  1720	        minor = 0;
  1721	    } else {
  1722	        minor = -ENOENT;
  1723	    }
  1724	    mutex_unlock(&nv_rs_rmapi_lock);
  1725	    return minor;
  1726	}
  1727	
  1728	int nv_rs_rmapi_node_gpu_runtime(struct pci_dev *pdev, struct nv_rs_gpu_owner *owner)
  1729	{
  1730	    int minor;
  1731	    if (!nv_rs_rmapi_state)
  1732	        return -ENODEV;
  1733	    mutex_lock(&nv_rs_rmapi_lock);
  1734	    minor = nv_rs_rmapi_gpu_minor(nv_rs_rmapi_state, pci_domain_nr(pdev->bus),
  1735	                                  pdev->bus->number, PCI_SLOT(pdev->devfn));
  1736	    if (minor >= 0 && minor < NV_RS_RMAPI_MAX_GPUS && nv_rs_rmapi_gpu_nodes[minor].live) {
  1737	        unsigned long flags;
  1738	        spin_lock_irqsave(&nv_rs_rmapi_gpu_dev_lock, flags);
  1739	        nv_rs_rmapi_gpu_nodes[minor].owner = owner;
  1740	        spin_unlock_irqrestore(&nv_rs_rmapi_gpu_dev_lock, flags);
  1741	        minor = 0;
  1742	    } else {
  1743	        minor = -ENOENT;
  1744	    }
  1745	    mutex_unlock(&nv_rs_rmapi_lock);
  1746	    return minor;
  1747	}
  1748	
  1749	/* The PCI function is leaving. Files of its device node may still be open: they keep
  1750	 * working as files (their clients are freed at release), but the GPU is gone from the
  1751	 * table, its devices are freed here and new opens fail. */
  1752	void nv_rs_rmapi_node_gpu_remove(struct pci_dev *pdev)
  1753	{
  1754	    void (*release)(void *cookie) = NULL;
  1755	    void *cookie = NULL;
  1756	    struct nv_rs_gpu_owner *owner = NULL;
  1757	    int minor;
  1758	    if (!nv_rs_rmapi_state)
  1759	        return;
  1760	    mutex_lock(&nv_rs_rmapi_lock);
  1761	    minor = nv_rs_rmapi_gpu_minor(nv_rs_rmapi_state, pci_domain_nr(pdev->bus),
  1762	                                  pdev->bus->number, PCI_SLOT(pdev->devfn));
  1763	    nv_rs_rmapi_gpu_remove(nv_rs_rmapi_state, pci_domain_nr(pdev->bus), pdev->bus->number,
  1764	                           PCI_SLOT(pdev->devfn));
  1765	    if (minor >= 0 && minor < NV_RS_RMAPI_MAX_GPUS && nv_rs_rmapi_gpu_nodes[minor].live) {
  1766	        unsigned long flags;
  1767	        spin_lock_irqsave(&nv_rs_rmapi_gpu_dev_lock, flags);
  1768	        nv_rs_rmapi_gpu_nodes[minor].live = false;
  1769	        nv_rs_rmapi_gpu_nodes[minor].pdev = NULL;
  1770	        owner = nv_rs_rmapi_gpu_nodes[minor].owner;
  1771	        nv_rs_rmapi_gpu_nodes[minor].owner = NULL;
  1772	        spin_unlock_irqrestore(&nv_rs_rmapi_gpu_dev_lock, flags);
  1773	        nv_rs_rmapi_gpu_nodes[minor].generation++;
  1774	        release = nv_rs_rmapi_gpu_nodes[minor].release;
  1775	        cookie = nv_rs_rmapi_gpu_nodes[minor].cookie;
  1776	        nv_rs_rmapi_gpu_nodes[minor].read32 = NULL;
  1777	        nv_rs_rmapi_gpu_nodes[minor].release = NULL;
  1778	        nv_rs_rmapi_gpu_nodes[minor].cookie = NULL;
  1779	    } else {
  1780	        minor = -1;
  1781	    }
  1782	    mutex_unlock(&nv_rs_rmapi_lock);
  1783	    if (owner)
  1784	        nv_rs_gpu_owner_runtime_stop(owner);
  1785	    nv_rs_rmapi_allocs_unmap_dev(&pdev->dev);
  1786	    nv_rs_uvm_unmap_gpu_dev(&pdev->dev);
  1787	    if (minor >= 0) {
  1788	#ifdef CONFIG_PROC_FS
  1789	        if (nv_rs_rmapi_gpu_nodes[minor].proc_dir) {
  1790	            proc_remove(nv_rs_rmapi_gpu_nodes[minor].proc_dir);
  1791	            nv_rs_rmapi_gpu_nodes[minor].proc_dir = NULL;
  1792	        }
  1793	#endif
  1794	        misc_deregister(&nv_rs_rmapi_gpu_nodes[minor].misc);
  1795	    }
  1796	    nv_rs_modeset_unregister_gpu((((u32)pci_domain_nr(pdev->bus) & 0xffffU) << 16) |
  1797	                                 ((u32)pdev->bus->number << 8) | (u32)PCI_SLOT(pdev->devfn));
  1798	    if (release)
  1805	    u8 bus = (u8)((gpu_id >> 8) & 0xffU);
  1806	    u8 slot = (u8)(gpu_id & 0xffU);
  1807	    struct nv_rs_gpu_owner *owner = NULL;
  1808	    struct nv_rs_rmapi_gpu_node *node;
  1809	    int minor, result;
  1810	
  1811	    if (!nv_rs_rmapi_state)
  1812	        return -ENODEV;
  1813	    mutex_lock(&nv_rs_rmapi_lock);
  1814	    minor = nv_rs_rmapi_gpu_minor(nv_rs_rmapi_state, domain, bus, slot);
  1815	    if (minor >= 0 && minor < NV_RS_RMAPI_MAX_GPUS && nv_rs_rmapi_gpu_nodes[minor].live)
  1816	        owner = nv_rs_rmapi_gpu_nodes[minor].owner;
  1817	    else
  1818	        minor = -ENODEV;
  1819	    mutex_unlock(&nv_rs_rmapi_lock);
  1820	    if (minor < 0)
  1821	        return minor;
  1822	    if (owner && nv_rs_runtime_engines()) {
  1823	        result = nv_rs_gpu_owner_runtime_start(owner);
  1824	        if (result)
  1825	            return result;
  1826	    }
  1827	    mutex_lock(&nv_rs_rmapi_lock);
  1828	    node = &nv_rs_rmapi_gpu_nodes[minor];
  1829	    result = node->live ? nv_rs_rmapi_gpu_open(nv_rs_rmapi_state, (u32)minor) : -ENODEV;
  1830	    if (!result)
  1831	        nv_rs_rmapi_read_attach_registers(node, (u32)minor);
  1832	    mutex_unlock(&nv_rs_rmapi_lock);
  1833	    return result;
  1834	}
  1835	
  1836	void nv_rs_rmapi_kernel_close_gpu(u32 gpu_id)
  1837	{
  1838	    u32 domain = (gpu_id >> 16) & 0xffffU;
  1839	    u8 bus = (u8)((gpu_id >> 8) & 0xffU);
  1840	    u8 slot = (u8)(gpu_id & 0xffU);
  1841	    int minor;
  1842	
  1843	    if (!nv_rs_rmapi_state)
  1844	        return;
  1845	    mutex_lock(&nv_rs_rmapi_lock);
  1846	    minor = nv_rs_rmapi_gpu_minor(nv_rs_rmapi_state, domain, bus, slot);
  1847	    if (minor >= 0 && minor < NV_RS_RMAPI_MAX_GPUS)
  1848	        nv_rs_rmapi_gpu_release(nv_rs_rmapi_state, (u32)minor);
  1849	    mutex_unlock(&nv_rs_rmapi_lock);
  1850	}
  1851	
  1852	u32 nv_rs_rmapi_handle_rc_fault(u32 gpu_id, u64 inst_ptr, u64 fault_va, u32 xid_code)
  1853	{
  1854	    u32 chid = 0;
  1855	    u32 tsg_id = 0;
  1856	    u32 diag[3] = {0, 0, 0};
  1857	    u32 notified = 0;
  1858	    char bdf[32];
  1859	
  1860	    if (!nv_rs_rmapi_state || !inst_ptr)
  1861	        return 0;
  1862	    snprintf(bdf, sizeof(bdf), "%04x:%02x:%02x.0",
  1863	             (gpu_id >> 16) & 0xffffu, (gpu_id >> 8) & 0xffu, gpu_id & 0xffu);
  1864	    mutex_lock(&nv_rs_rmapi_lock);
  1865	    notified = nv_rs_rmapi_rc_recover_fault(gpu_id, inst_ptr, xid_code, &chid, &tsg_id, diag);
  1866	    mutex_unlock(&nv_rs_rmapi_lock);
  1867	    pr_err("NVRM: Xid (PCI:%s): %u, pid=%d, name=%s, Channel %08x, TSG %u, FaultVA 0x%llx (inst=0x%llx notified=%u gr_st=0x%x ctx=0x%x eng=0x%x)\n",
  1868	           bdf, xid_code, task_pid_nr(current), current->comm,
  1869	           chid, tsg_id, (unsigned long long)fault_va,
  1870	           (unsigned long long)inst_ptr, notified, diag[0], diag[1], diag[2]);
  1871	    return notified;
  1872	}
  1890	        /* The chipset input of the host capabilities: the first host bridge the PCI core
  1891	         * lists (configuration ids only; nothing of a GPU is touched). */
  1892	        struct pci_dev *bridge = pci_get_class(PCI_CLASS_BRIDGE_HOST << 8, NULL);
  1893	        if (bridge) {
  1894	            nv_rs_rmapi_set_host_bridge(state, bridge->vendor, bridge->device);
  1895	            pci_dev_put(bridge);
  1896	        }
  1897	        nv_rs_rmapi_set_force_p2p(state, force_p2p);
  1898	        if (!nv_rs_rmapi_set_gsp_abi(gsp_abi))
  1899	            pr_warn("nvidia_rs: gsp_abi=%u is not 580, 595 or 620, keeping the default GSP-RM ABI\n",
  1900	                    gsp_abi);
  1901	        if (driver_version && *driver_version)
  1902	            nv_rs_rmapi_set_driver_version(driver_version, strlen(driver_version));
  1903	    }
  1904	    nv_rs_rmapi_state = state;
  1905	    result = misc_register(&nv_rs_rmapi_device);
  1906	    if (result) {
  1907	        nv_rs_rmapi_state = NULL;
  1908	        kvfree(state);
  1909	    } else {
  1910	        nv_rs_proc_init();
  1911	    }
  1912	    return result;
  1913	}
  1914	
  1915	void nv_rs_rmapi_node_exit(void)
  1916	{
  1917	    if (!nv_rs_rmapi_state)
  1918	        return;
  1919	    /* Deregistration waits for no one: open files pin the module, so none exist here. The
  1920	     * PCI driver removes its GPUs' device nodes before this runs; a node that is still
  1921	     * live is removed here. */
  1922	    {
  1923	        int gpu;
  1924	        for (gpu = 0; gpu < NV_RS_RMAPI_MAX_GPUS; gpu++) {
  1925	            if (nv_rs_rmapi_gpu_nodes[gpu].live) {
  1926	                nv_rs_rmapi_gpu_nodes[gpu].live = false;
  1927	                nv_rs_rmapi_gpu_nodes[gpu].generation++;
  1928	                misc_deregister(&nv_rs_rmapi_gpu_nodes[gpu].misc);
  1929	                if (nv_rs_rmapi_gpu_nodes[gpu].release)
  1930	                    nv_rs_rmapi_gpu_nodes[gpu].release(nv_rs_rmapi_gpu_nodes[gpu].cookie);
  1931	                nv_rs_rmapi_gpu_nodes[gpu].read32 = NULL;
  1932	                nv_rs_rmapi_gpu_nodes[gpu].release = NULL;
  1933	            }
  1934	        }
  1935	    }
  1936	    nv_rs_proc_exit();
  1937	    misc_deregister(&nv_rs_rmapi_device);
  1938	    /* Every file is released by now, and with it every client and its memory objects: the
  1939	     * list is empty and no record exists. Anything else is a leak: it is reported, and
  1940	     * what is still on the list is freed. */
  1941	    if (nv_rs_rmapi_alloc_total)
  1942	        pr_err("nvidia_rs: rmapi memory: %llu pages still allocated at node exit\n",
  1943	               nv_rs_rmapi_alloc_total);
  1944	    while (!list_empty(&nv_rs_rmapi_allocs)) {
  1945	        struct nv_rs_rmapi_alloc *alloc =
  1946	            list_first_entry(&nv_rs_rmapi_allocs, struct nv_rs_rmapi_alloc, link);
  1947	        list_del(&alloc->link);
  1948	        alloc->users = 1;
  1949	        nv_rs_rmapi_alloc_put(alloc);
  1950	    }
  1951	    nv_rs_rmapi_close(nv_rs_rmapi_state, U64_MAX);
  1952	    nv_rs_rmapi_trim_page_pools(0);
  1953	    kvfree(nv_rs_rmapi_state);
  1954	    nv_rs_rmapi_state = NULL;
  1955	    if (atomic64_read(&nv_rs_rmapi_kvalloc_live) != 0)
  1956	        pr_err("nvidia_rs: rmapi slab: %lld dynamic allocations still live at node exit\n",
  1957	               (long long)atomic64_read(&nv_rs_rmapi_kvalloc_live));
  1958	}
./target/vm-module/rmapi_node.c:50:extern int nv_rs_rmapi_init(void *node);
./target/vm-module/rmapi_node.c:1878:    result = nv_rs_rmapi_init(state);
./kernel-open/nvidia/rmapi_node.c:50:extern int nv_rs_rmapi_init(void *node);
./kernel-open/nvidia/rmapi_node.c:1884:    result = nv_rs_rmapi_init(state);
./src/nvidia/kernel/rmapi_node.rs:1165:pub unsafe extern "C" fn nv_rs_rmapi_init(node: *mut Node) -> i32 {
  3825	            }
  3826	            // NV2080_CTRL_CMD_CLK_VALIDATE_DOMAIN (`_nv058684rm`)
  3827	            0x2080_2607 if params.len() >= 4 => {
  3828	                let dom = u32::from_le_bytes([params[0], params[1], params[2], params[3]]);
  3829	                Some(eng.pmu_validate_clock_domain(dom))
  3830	            }
  3831	            // NV2080_CTRL_CMD_GPU_GET_MIG_MODE / KMIGMGR active query (`_nv041838rm`)
  3832	            0x2080_3801 if params.len() >= 4 => {
  3833	                let flags = u32::from(eng.mig_mgr.is_mig_active())
  3834	                    | (u32::from(eng.mig_mgr.hw_supported) << 1);
  3835	                let b = flags.to_le_bytes();
  3836	                params[0] = b[0];
  3837	                params[1] = b[1];
  3838	                params[2] = b[2];
  3839	                params[3] = b[3];
  3840	                Some(NvStatus::OK)
  3841	            }
  3842	            _ => None,
  3843	        }
  3844	    }
  3845	
  3846	    #[inline(never)]
  3847	    pub fn deactivate_gpu(&mut self, gpu_id: u32) {
  3848	        for eng in self.engines.iter_mut() {
  3849	            if eng.active && eng.gpu_id != gpu_id {
  3850	                for link in eng.nvlink_links.iter_mut() {
  3851	                    if link.remote_gpu_id == gpu_id {
  3852	                        link.active = false;
  3853	                        link.remote_gpu_id = 0;
  3854	                        link.remote_link = 0;
  3855	                    }
  3856	                }
  3857	            }
  3858	        }
  3859	        for eng in self.engines.iter_mut() {
  3860	            if eng.gpu_id == gpu_id && (eng.active || !eng.pci.is_null()) {
  3861	                eng.deactivate();
  3862	            }
  3863	        }
  3864	    }
  3865	
  3866	    /// Marks `gpu_id` as MINION-ready and automatically discovers & trains all GV100
  3867	    /// NVLink 2.0 peer links across all currently active `nvlink_ready` GPUs.
  3868	    #[inline(never)]

exec
/bin/bash -c "nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '1440,1519p;1869,1898p;3300,3326p;3352,3388p;3539,3566p'; nl -ba src/nvidia/kernel/adapter_start.rs | sed -n '1630,1743p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
  1440	        if link.clock_boost {
  1441	            let _ = nv_rs_core::gpu::gsp_boot_gb20x::gb20x_disable_clock_boost(
  1442	                &mut host,
  1443	                unsafe { &mut (*ws).r595_fsp_pkt },
  1444	                nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.fsp,
  1445	            );
  1446	        }
  1447	        if rpc.fatal {
  1448	            r595_latch_recovery(self.gpu_id);
  1449	        }
  1450	        let note_val = match unloaded.status {
  1451	            Ok(()) => 0,
  1452	            Err(s) => 0x8000_0000 | s.0,
  1453	        };
  1454	        unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, note_val) };
  1455	        let decision =
  1456	            nv_rs_core::gpu::gsp_boot_r595::r595_teardown(true, unloaded.halted, false);
  1457	        let owned = HeapWorkspace(unsafe { NonNull::new_unchecked(ws) });
  1458	        self.workspace = ptr::null_mut();
  1459	        self.engine.r595 = R595Link::NONE;
  1460	        if decision == nv_rs_core::gpu::gsp_boot_r595::R595Teardown::Release {
  1461	            let _ = retire_r595(self.gpu_id, self.pci, owned, dma);
  1462	        } else {
  1463	            if unsafe { nv_rs_bus_master_off(self.pci) } != 0 {
  1464	                unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, 0xdead_0004) };
  1465	            }
  1466	            unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, 0xdead_0001) };
  1467	            park_r595(self.gpu_id, owned, dma, true);
  1468	        }
  1469	        self.active = false;
  1470	        self.gpu_id = 0;
  1471	        self.pci = ptr::null_mut();
  1472	    }
  1473	
  1474	    #[inline(never)]
  1475	    fn teardown(&mut self) {
  1476	        if self.active && !self.engine.r595.ws.is_null() && !self.pci.is_null() {
  1477	            self.teardown_r595();
  1478	            return;
  1479	        }
  1480	        if self.active && !self.pci.is_null() && !self.workspace.is_null() {
  1481	            let queue = match (
  1482	                self.dma.as_mut(),
  1483	                self.cmdq_dma.as_ref(),
  1484	                self.msgq_dma.as_ref(),
  1485	            ) {
  1486	                (Some(dma), Some(cmdq), Some(msgq)) => Some(GspQueueDma {
  1487	                    dma,
  1488	                    cmdq,
  1489	                    msgq,
  1490	                }),
  1491	                _ => None,
  1492	            };
  1493	            let mut host = GspPciHost {
  1494	                pci: self.pci,
  1495	                reg_save_area: [0; 8],
  1496	                queue,
  1497	            };
  1498	            let ws = unsafe { &mut *self.workspace };
  1499	            let st = self.engine.unloading_guest_driver(
  1500	                &mut host,
  1501	                &mut ws.cmdq,
  1502	                &mut ws.msgq,
  1503	                &mut ws.scratch,
  1504	                &mut ws.tx_payload,
  1505	                &mut ws.rx_payload,
  1506	                false,
  1507	                false,
  1508	                0,
  1509	            );
  1510	            let note_val = match st {
  1511	                Ok(s) => s.0,
  1512	                Err(s) => 0x8000_0000 | s.0,
  1513	            };
  1514	            unsafe { nv_rs_bringup_note(self.pci, NOTE_GSP_UNLOAD, note_val) };
  1515	        }
  1516	        // `kgspTeardown_TU102` resets the GSP before FWSEC-SB and Booter Unload, so the
  1517	        // engine can no longer write through the addresses it was handed before anything
  1518	        // it addressed is torn down. A failed `UNLOADING_GUEST_DRIVER` leaves GSP-RM
  1519	        // running, which is exactly when that ordering matters.
  1869	pub fn run_gsp_live_session(pci: *mut c_void) {
  1870	    extern "C" {
  1871	        fn nv_rs_runtime_park(pci: *mut c_void);
  1872	        fn nv_rs_runtime_current_is_worker(pci: *mut c_void) -> bool;
  1873	        fn nv_rs_runtime_worker_parked(pci: *mut c_void) -> bool;
  1874	        fn nv_rs_rm_api_lock();
  1875	        fn nv_rs_rm_api_unlock();
  1876	    }
  1877	    let gpu_id = unsafe { nv_rs_pci_gpu_id(pci) };
  1878	    if !has_active_session(gpu_id) {
  1879	        return;
  1880	    }
  1881	    // Only the GPU's runtime worker parks (Codex round 46). A first-open on any other thread
  1882	    // (the diagnostic node) leaves a session a parked worker owns alone; one it installed
  1883	    // itself has no owner to keep it, so it is torn down again, as before level 9 existed.
  1884	    if !unsafe { nv_rs_runtime_current_is_worker(pci) } {
  1885	        if !unsafe { nv_rs_runtime_worker_parked(pci) } {
  1886	            teardown_gsp_rm(gpu_id);
  1887	        }
  1888	        return;
  1889	    }
  1890	    // `nv_rs_runtime_park` expects the RM API lock held: it drops it on the first park (so
  1891	    // other GPUs can initialize), completes GV100-only GR-reset/HSHUB requests with -ENOSYS,
  1892	    // and takes the lock back when stop is requested.
  1893	    unsafe { nv_rs_rm_api_lock() };
  1894	    unsafe { nv_rs_runtime_park(pci) };
  1895	    // Lock order rm_api -> nv_rs_rmapi_lock, as everywhere else.
  1896	    teardown_gsp_rm(gpu_id);
  1897	    unsafe { nv_rs_rm_api_unlock() };
  1898	}
  3300	/// boot buffer, queue included) and the DMA context stay owned by the session; RM
  3301	/// forwarding reaches the queue through the engine's `R595Link`. A free slot was reserved
  3302	/// at boot entry under the R595 boot claim.
  3303	#[inline(never)]
  3304	fn install_r595_session(
  3305	    gpu_id: u32,
  3306	    pci: *mut c_void,
  3307	    family: ArchFamily,
  3308	    ws: HeapWorkspace,
  3309	    dma: LinuxDma,
  3310	    rpc: nv_rs_core::gpu::gsp_boot_r595::R595Rpc,
  3311	    clock_boost: bool,
  3312	) -> bool {
  3313	    // Published under the forwarding lock, with `active` set only once the slot is complete.
  3314	    let _publish = SessionPublishGuard::acquire();
  3315	    let pool = unsafe { &mut *ptr::addr_of_mut!(GSP_SESSIONS) };
  3316	    let Some(slot) = pool.sessions.iter_mut().find(|s| !s.active) else {
  3317	        // Unreachable: checked at entry. Never free memory a running GSP addresses.
  3318	        park_r595(gpu_id, ws, dma, true);
  3319	        return false;
  3320	    };
  3321	    slot.gpu_id = gpu_id;
  3322	    slot.pci = pci;
  3323	    slot.family = family;
  3324	    slot.engine = GspRpcEngine::new(RingIndices::new(GSP_RING_PAGES), GSP_RPC_POLL_ITERS);
  3325	    slot.workspace = ws.into_raw();
  3326	    slot.dma = Some(dma);
  3352	        return Err(-95);
  3353	    }
  3354	    let fw_family = GspFirmwareChipFamily::from_boot_id(&boot_id);
  3355	    if fw_family == GspFirmwareChipFamily::Null {
  3356	        return Err(-95);
  3357	    }
  3358	    let pci = lease.pci_token();
  3359	    unsafe {
  3360	        nv_rs_bringup_note(pci, NOTE_GSP_FAMILY, fw_family as u32);
  3361	        nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 1);
  3362	    }
  3363	    // Preserve software-only no-write gate when bringup=0.
  3364	    if level == 0 {
  3365	        return Err(-95);
  3366	    }
  3367	
  3368	    // A live session already owns this GPU's GSP, so a second open of the node must reuse
  3369	    // it. Booting again would hand GSP a second set of payload addresses, and
  3370	    // `GspSessionPool::install` would then tear down (reset included) the session it had
  3371	    // just created, publishing a session whose engine is stopped.
  3372	    if level >= 9 && has_session_for(unsafe { nv_rs_pci_gpu_id(pci) }) {
  3373	        return Ok(());
  3374	    }
  3375	
  3376	    // R595 with no bootstrap for this chip: refuse before requesting (and discarding) a
  3377	    // 70+ MB firmware image, so the result is always -EOPNOTSUPP, never -ENOENT.
  3378	    if gsp_abi() == GspAbiVersion::R595
  3379	        && !r595_bootstrap_available(fw_family)
  3380	    {
  3381	        note_r595_exit(pci, 0, Err(-95));
  3382	        return Err(-95);
  3383	    }
  3384	    // R595: one boot at a time, and never for a GPU latched "reset required"; both are
  3385	    // decided before the firmware request and held until the boot returns.
  3386	    let _r595_claim = if gsp_abi() == GspAbiVersion::R595 {
  3387	        let Some(claim) = R595BootClaim::take() else {
  3388	            note_r595_exit(pci, 0, Err(-16));
  3539	            nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 3);
  3540	        }
  3541	        Ok(outcome)
  3542	    })();
  3543	
  3544	    match outcome_res {
  3545	        Ok(outcome) if level >= 9 => {
  3546	            let gpu_id = unsafe { nv_rs_pci_gpu_id(pci) };
  3547	            let _publish = SessionPublishGuard::acquire();
  3548	            let pool = unsafe { &mut *ptr::addr_of_mut!(GSP_SESSIONS) };
  3549	            if let Err(e) = pool.install(
  3550	                gpu_id,
  3551	                pci,
  3552	                family,
  3553	                outcome.indices,
  3554	                dma,
  3555	                wpr_dma,
  3556	                cmdq_dma,
  3557	                msgq_dma,
  3558	                ws,
  3559	            ) {
  3560	                return Err(e);
  3561	            }
  3562	            // Push Dynamic BAR1 P2P + unprivileged profiling + optional ECC disable registry table.
  3563	            if let Some(session) = pool
  3564	                .sessions
  3565	                .iter_mut()
  3566	                .find(|s| s.active && s.gpu_id == gpu_id)
  1630	    use nv_rs_core::gpu::legacy_hal::{mmu_v2_pascal, pre_gsp_boot, MmioOp};
  1631	
  1632	    let pci = lease.pci_token();
  1633	    unsafe {
  1634	        nv_rs_bringup_note(pci, NOTE_LEGACY_CHIP, profile.hal_index);
  1635	        nv_rs_bringup_note(pci, NOTE_LEGACY_STAGE, 1);
  1636	    }
  1637	    if level == 0 {
  1638	        return Err(-95);
  1639	    }
  1640	
  1641	    let mut guard = unsafe { lease.lock_register_io() }?;
  1642	
  1643	    // 1. ACR bootstrap plan (`_nv016915rm` GM10X unsupported, `_nv016827rm` GM20X PMU,
  1644	    //    `_nv016828rm` GP100 PMU, `_nv016888rm` GP102..GP108 SEC2) + WPR1 bounds query.
  1645	    match pre_gsp_boot::acr_bootstrap_plan(profile.id) {
  1646	        Ok(plan) => {
  1647	            unsafe { nv_rs_bringup_note(pci, NOTE_LEGACY_ACR, plan.falcon_base) };
  1648	            let wpr_ops = pre_gsp_boot::encode_wpr_query_mmio();
  1649	            let _ = exec_legacy_mmio_ops(&mut guard, &wpr_ops)?;
  1650	        }
  1651	        Err(_) => {
  1652	            // GM107/GM108: ACR not supported (`0x56`), proceed cleanly without ACR.
  1653	            unsafe { nv_rs_bringup_note(pci, NOTE_LEGACY_ACR, 0) };
  1654	        }
  1655	    }
  1656	
  1657	    // 2. PMU PRI engine reset (`_nv052252rm` on GP102..GP108: `0x10a3c0` + 10 readbacks).
  1658	    if profile.pmu_pri_reset {
  1659	        let mut pmu_ops = [MmioOp::Read32 { reg: 0 }; 11];
  1660	        if let Ok(n) = pre_gsp_boot::pmu_pri_reset_mmio(profile.id, false, &mut pmu_ops) {
  1661	            let _ = exec_legacy_mmio_ops(&mut guard, &pmu_ops[..n])?;
  1662	        }
  1663	    }
  1664	
  1665	    // 3. Pascal `0xb069` single-queue replayable fault interrupt (`_nv040696rm`: `0x160 = 0x200`).
  1666	    if profile.id.is_pascal() {
  1667	        if let Ok(op) = mmu_v2_pascal::fault_intr_mmio(
  1668	            mmu_v2_pascal::PASCAL_FAULT_QUEUE_REPLAYABLE,
  1669	            true,
  1670	        ) {
  1671	            let _ = exec_legacy_mmio_ops(&mut guard, &[op])?;
  1672	        }
  1673	    }
  1674	
  1675	    // 4. FECS golden context size discovery (`FECS_METHOD_DISCOVER_IMAGE_SIZE = 0x10`).
  1676	    let fecs_ops =
  1677	        pre_gsp_boot::fecs_method_push_mmio(pre_gsp_boot::FECS_METHOD_DISCOVER_IMAGE_SIZE, 0);
  1678	    let fecs_size = exec_legacy_mmio_ops(&mut guard, &fecs_ops)?;
  1679	    let main_ctx_size = if fecs_size >= 0x1000 && fecs_size != u32::MAX {
  1680	        u64::from(fecs_size)
  1681	    } else {
  1682	        0x18_0000
  1683	    };
  1684	    unsafe {
  1685	        nv_rs_bringup_note(pci, NOTE_LEGACY_FECS_SZ, main_ctx_size as u32);
  1686	        nv_rs_bringup_note(pci, NOTE_LEGACY_STAGE, 2);
  1687	    }
  1688	
  1689	    drop(guard);
  1690	
  1691	    #[cfg(not(nv_rs_edu_guest))]
  1692	    if runtime {
  1693	        unsafe {
  1694	            crate::rmapi_node::activate_legacy_runtime(pci, profile, main_ctx_size);
  1695	        }
  1696	        unsafe { nv_rs_bringup_note(pci, NOTE_LEGACY_STAGE, 3) };
  1697	        return Ok(());
  1698	    }
  1699	
  1700	    if runtime {
  1701	        Ok(())
  1702	    } else {
  1703	        Err(-95)
  1704	    }
  1705	}
  1706	
  1707	/// # Safety
  1708	/// A published owner serializes device-node access against destruction of
  1709	/// the key storage. This entry runs in sleepable VFS context.
  1710	#[no_mangle]
  1711	pub unsafe extern "C" fn nv_rs_gpu_first_open(key: *const gpu_registry::Key) -> i32 {
  1712	    if key.is_null() || !(key as usize).is_multiple_of(core::mem::align_of::<gpu_registry::Key>()) {
  1713	        return -22;
  1714	    }
  1715	    let result: Result<(), i32> = (|| {
  1716	        let lease = gpu_registry::acquire(key.read())?;
  1717	        lease.with_open_power(|| {
  1718	            // Detect architecture from (PMC_BOOT_0, PMC_BOOT_42):
  1719	            // - Turing / Ampere / Ada / Hopper / Blackwell -> GSP-RM firmware loader & live RPC session.
  1720	            // - Maxwell (GM107-GM206) / Pascal (GP100-GP108) -> pre-GSP legacy_hal bring-up & runtime.
  1721	            // - Volta (GV100) -> existing pre-GSP faithful first-open path (100% unchanged).
  1722	            let boot = lease.boot()?;
  1723	            let boot_id = nv_rs_core::gpu::chip_arch::BootId::from_pmc_boot(boot.boot0, boot.boot42);
  1724	            if crate::gsp_bringup::is_gsp_rm_arch(&boot_id) {
  1725	                let runtime = unsafe { nv_rs_runtime_engines() };
  1726	                let level = if runtime {
  1727	                    9
  1728	                } else {
  1729	                    unsafe { nv_rs_bringup_level() }
  1730	                };
  1731	                let booted = crate::gsp_bringup::boot_gsp_rm(&lease, boot_id, level);
  1732	                // A kept live session parks this thread until the runtime owner stops it.
  1733	                if booted.is_ok() && level >= 9 {
  1734	                    crate::gsp_bringup::run_gsp_live_session(lease.pci_token());
  1735	                }
  1736	                return booted;
  1737	            }
  1738	            if let Some(legacy_profile) =
  1739	                nv_rs_core::gpu::legacy_hal::chip::profile_for_pmc_boot(boot.boot0, boot.boot42)
  1740	            {
  1741	                let runtime = unsafe { nv_rs_runtime_engines() };
  1742	                let level = if runtime {
  1743	                    9

exec
/bin/bash -c "cd /mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src && grep -nE 'ada_w|ada_b|final_ada|final_norm|vout_w|weight_scale|folded_bias|Model::Model|split|path =' models/h3/dit.cu; nl -ba dsh_gen.cu | sed -n '48,159p'; grep -rnE 'job.*loras|class Job|struct Job' . | head -60" in /mnt/6tb/nvdriver
 succeeded in 0ms:
307:      get(l.scale, k + ".weight_scale", CCUDA_F32);
326:  return f.has("blocks.0.adaln_proj.linear.weight") && f.has("token_refiner.final_norm.weight") &&
332:  m->path = f.path;
368:    if (ada) ld.get(b.ada_w, p + ".adaln_proj.linear.weight", CCUDA_F32), ld.get(b.ada_b, p + ".adaln_proj.linear.bias", CCUDA_F32);
372:  ld.get(m->refiner_norm, "token_refiner.final_norm.weight", CCUDA_BF16);
375:  ld.get(m->final_norm, "final_layer.norm.weight", CCUDA_BF16);
376:  ld.get(m->final_ada_w, "final_layer.adaln_proj.linear.weight", CCUDA_F32);
377:  ld.get(m->final_ada_b, "final_layer.adaln_proj.linear.bias", CCUDA_F32);
378:  ld.get(m->vout_w, "final_layer.video_out.weight", CCUDA_F32), ld.get(m->vout_b, "final_layer.video_out.bias", CCUDA_F32);
588:    for (int i = 0; i < nblk; i++) p.w[i] = m.blocks[i].ada_w.ptr<float>(), p.b[i] = m.blocks[i].ada_b.ptr<float>();
593:  linear_f32(U, 2 * D, m.tdim, temb.ptr<float>(), m.final_ada_w, m.final_ada_b, fmod.ptr<float>());
640:    final_mod_k<<<(unsigned)n, 256, 0, st()>>>(h.ptr<bf16>() + (size_t)r0 * D, m.final_norm.ptr<bf16>(), fm, fm + D, D,
647:  head(v0, n_video, S.row_v, m.vout_w, m.vout_b, m.video_c * 4, vrows, y_video);
    48	
    49	namespace fs = std::filesystem;
    50	
    51	namespace {
    52	cudaStream_t st() { return compute_stream(); }
    53	unsigned nb(size_t n) { return (unsigned)((n + 255) / 256); }
    54	
    55	// ------------------------------------------------------------------ job fields
    56	struct Job {
    57	  const JVal& j;
    58	  std::string str(const char* k, const std::string& def = "") const {
    59	    const JVal* v = j.get(k);
    60	    return v && v->t == JVal::STR ? v->s : def;
    61	  }
    62	  double num(const char* k, double def) const {
    63	    const JVal* v = j.get(k);
    64	    if (!v) return def;
    65	    if (v->t == JVal::NUM) return v->n;
    66	    if (v->t == JVal::STR && !v->s.empty()) return atof(v->s.c_str());
    67	    return def;
    68	  }
    69	  std::vector<std::string> list(const char* k) const {
    70	    std::vector<std::string> out;
    71	    const JVal* v = j.get(k);
    72	    if (v && v->t == JVal::ARR)
    73	      for (auto& e : v->a)
    74	        if (e.t == JVal::STR) out.push_back(e.s);
    75	    if (v && v->t == JVal::STR && !v->s.empty()) out.push_back(v->s);
    76	    return out;
    77	  }
    78	  // "WxH" in size, else width / height
    79	  void size(int& w, int& h, int dw, int dh) const {
    80	    w = (int)num("width", dw), h = (int)num("height", dh);
    81	    std::string s = str("size");
    82	    int a, b;
    83	    if (sscanf(s.c_str(), "%dx%d", &a, &b) == 2) w = a, h = b;
    84	  }
    85	  std::vector<std::pair<std::string, float>> loras(const std::string& model) const {
    86	    std::vector<std::pair<std::string, float>> out;
    87	    const JVal* v = j.get("loras");
    88	    if (!v || v->t != JVal::ARR) return out;
    89	    for (auto& e : v->a) {
    90	      std::string name = e.t == JVal::STR ? e.s : (e.get("name") ? e["name"].s : "");
    91	      float s = e.t == JVal::OBJ && e.get("strength") ? (float)e["strength"].n : 1.f;
    92	      if (name.empty()) continue;
    93	      if (name.rfind(model + "/", 0) != 0) fail("lora " + name + " must live under loras/" + model + "/");
    94	      out.push_back({model_file("loras", name), s});
    95	    }
    96	    if (out.size() > 4) out.resize(4);
    97	    return out;
    98	  }
    99	  static std::string model_file(const std::string& folder, const std::string& name) {
   100	    std::string p = paths().find_model(folder, name);
   101	    if (p.empty()) fail("model not found: " + folder + "/" + name);
   102	    return p;
   103	  }
   104	};
   105	
   106	// ------------------------------------------------------------------ resident models
   107	// Everything loaded stays until VRAM runs short; then the least recently used entries go first.
   108	struct Resident {
   109	  std::shared_ptr<void> obj;
   110	  double used = 0;
   111	};
   112	std::map<std::string, Resident> g_res;
   113	std::map<std::string, std::string> g_pin;  // keys the running job holds (never evicted mid-job)
   114	
   115	size_t free_vram() {
   116	  size_t f = 0, t = 0;
   117	  CK(cudaStreamSynchronize(st()));
   118	  CK(cudaMemGetInfo(&f, &t));
   119	  return f;
   120	}
   121	void trim_pool() {
   122	  int dev;
   123	  cudaMemPool_t pool;
   124	  CK(cudaStreamSynchronize(st()));
   125	  CK(cudaGetDevice(&dev));
   126	  CK(cudaDeviceGetDefaultMemPool(&pool, dev));
   127	  CK(cudaMemPoolTrimTo(pool, 0));
   128	}
   129	// Evicts unpinned residents (oldest first) until `need` bytes are free.
   130	void make_room(size_t need) {
   131	  trim_pool();
   132	  while (free_vram() < need) {
   133	    auto victim = g_res.end();
   134	    for (auto it = g_res.begin(); it != g_res.end(); ++it)
   135	      if (!g_pin.count(it->first) && it->second.obj.use_count() == 1 &&
   136	          (victim == g_res.end() || it->second.used < victim->second.used))
   137	        victim = it;
   138	    if (victim == g_res.end()) return;  // nothing left to drop: let the allocation try
   139	    fprintf(stderr, "dsh-gen: evict %s\n", victim->first.c_str());
   140	    g_res.erase(victim);
   141	    trim_pool();
   142	  }
   143	}
   144	size_t file_size(const std::string& p) {
   145	  struct stat sb;
   146	  return stat(p.c_str(), &sb) == 0 ? (size_t)sb.st_size : 0;
   147	}
   148	// key: kind + path. bytes: what loading it will take (file size is a good bound). Pins it for this job.
   149	template <class T> std::shared_ptr<T> resident(const std::string& key, size_t bytes, std::function<std::shared_ptr<T>()> load) {
   150	  g_pin[key] = key;
   151	  auto it = g_res.find(key);
   152	  if (it != g_res.end()) {
   153	    it->second.used = now_s();
   154	    return std::static_pointer_cast<T>(it->second.obj);
   155	  }
   156	  make_room(bytes + (4ull << 30));
   157	  double t0 = now_s();
   158	  std::shared_ptr<T> o = load();
   159	  CK(cudaStreamSynchronize(st()));
./models/h3/upload.h:22:  struct Job {
./dsh_gen.cu:56:struct Job {
./dsh_gen.cu:253:  auto lo = job.loras("anima");
./dsh_gen.cu:523:  if (job.num("vbvr", 1) != 0) lo.push_back({Job::model_file("loras", kH3Lora), 1.f});
./dsh_gen.cu:524:  for (auto& l : job.loras("h3")) lo.push_back(l);
./dsh_gen.cu:663:    h3::apply_loras(*dit, job.loras("p-h3"));

exec
/bin/bash -c "cd /tmp/claude-1000/-mnt-6tb-nvdriver/1a833801-850e-4e84-ae13-d90ee6f3a96a/scratchpad/ext && cat NoiraDEVILNodes/NoiraDEVIL_H3_HyperDriveV4/cache_core.py && grep -nEi 'segments|eligible|step_index|fraction|video_start|audio_start' NoiraDEVILNodes/NoiraDEVIL_H3_HyperDriveV4/__init__.py | head -100 && python3 - <<'PY'
import json,re,collections,struct,pathlib
for p in [*pathlib.Path('/mnt/6tb/daraskDSH/loras/h3/external').glob('*.safetensors'),pathlib.Path('base_hdr.json')]:
 if p.suffix=='.json': j=json.load(open(p))
 else:
  with p.open('rb') as f: j=json.loads(f.read(int.from_bytes(f.read(8),'little')))
 print(p.name,len(j)); print(collections.Counter(re.sub(r'(blocks\\.)\\d+',r'\\1N',k) for k in j).most_common(90))
PY" in /mnt/6tb/nvdriver
 succeeded in 0ms:
"""Schedule-local first-block residual cache with explicit tail dispatch."""
import math
import torch

class ResidualState:
    def __init__(self, threshold, max_hits, temporal_guard):
        self.threshold=threshold
        self.max_hits=max_hits
        self.temporal_guard=temporal_guard
        self.reset()

    def reset(self):
        self.previous=None
        self.tail=None
        self.consecutive=0

    def decide(self, residual, eligible, segments, frames):
        previous=self.previous
        if not eligible or previous is None or self.tail is None or self.consecutive>=self.max_hits:
            return False,None
        if previous.shape!=residual.shape or previous.dtype!=residual.dtype or previous.device!=residual.device:
            return False,None
        # Preserve FBC's BF16 metric; explicit audio and per-frame guards additionally
        # prevent a global average from masking local changes.
        def relative(a,b,dim=None):
            return (a-b).abs().mean(dim=dim)/b.abs().mean(dim=dim).clamp(min=1e-8)
        score=float(relative(residual,previous).item())
        for start,end,kind in segments:
            if kind=="audio" and end>start:
                local=float(relative(residual[start:end],previous[start:end]).item())
                if not math.isfinite(local): return False,local
                score=max(score,local)
            if kind=="video" and self.temporal_guard and frames and (end-start)%frames==0:
                a=residual[start:end].reshape(frames,-1,residual.shape[-1])
                b=previous[start:end].reshape_as(a)
                local=float(relative(a,b,dim=(1,2)).max().item())
                if not math.isfinite(local): return False,local
                score=max(score,local)
        return math.isfinite(score) and score<=self.threshold,score

    def refresh(self,residual,first,output):
        self.previous=residual.detach()
        self.tail=(output-first).detach()
        self.consecutive=0

    def reuse(self,first):
        self.consecutive+=1
        return first+self.tail

def dispatch(blocks,h,run_group,state,eligible,segments,frames):
    # The first block has its own queue. On a hit, the tail group is never
    # enqueued, pinned, transferred or evaluated by this dispatcher.
    initial=h.detach().clone()
    first=run_group(blocks[:1],h,0)
    residual=first-initial
    del initial
    hit,score=state.decide(residual,eligible,segments,frames)
    if hit:
        return state.reuse(first),True,score
    baseline=first.detach().clone()
    output=run_group(blocks[1:],first,1)
    state.refresh(residual,baseline,output)
    return output,False,score
82:        def scoped(h,t_emb,mod_segments,layout,opts):
85:                return original(h,t_emb,mod_segments,layout,opts)
88:                return original(h,t_emb,mod_segments,layout,opts)
89:            if any(k not in {"text","audio","video"} for _,_,k in layout.segments):
91:                return original(h,t_emb,mod_segments,layout,opts)
94:                return original(h,t_emb,mod_segments,layout,opts)
98:                return original(h,t_emb,mod_segments,layout,opts)
104:                return original(h,t_emb,mod_segments,layout,opts)
105:            sig=(tuple(layout.signature),tuple(layout.segments),tuple(h.shape),h.dtype,h.device,cond,uuids)
112:            eligible=self.end<=sigma<=self.start and sigma>last+1e-6
126:                        x=block(x,t_emb,mod_segments,rope,transformer_options=opts)
129:                            x=block(x,t_emb,mod_segments,rope,transformer_options=opts)
139:            output,hit,score=dispatch(list(model.blocks),h,run_group,self.state,eligible,layout.segments,layout.signature[1])
pi_h3_1_5_4step_adapter.safetensors 358
[('transformer_blocks.N.adaln_proj.linear.weight', 50), ('transformer_blocks.N.attn.to_out.0.lora_A.weight', 50), ('transformer_blocks.N.attn.to_out.0.lora_B.weight', 50), ('transformer_blocks.N.ff.net.0.proj.lora_A.weight', 50), ('transformer_blocks.N.ff.net.0.proj.lora_B.weight', 50), ('transformer_blocks.N.ff.net.2.lora_A.weight', 50), ('transformer_blocks.N.ff.net.2.lora_B.weight', 50), ('__metadata__', 1), ('audio_proj_out.bias', 1), ('audio_proj_out.weight', 1), ('norm_out.linear.bias', 1), ('norm_out.linear.weight', 1), ('norm_out.norm.weight', 1), ('proj_out.bias', 1), ('proj_out.weight', 1)]
H3_VBVR_Pro-V2.safetensors 624
[('lora_unet_blocks_0_attn_out_proj.alpha', 1), ('lora_unet_blocks_0_attn_out_proj.lora_down.weight', 1), ('lora_unet_blocks_0_attn_out_proj.lora_up.weight', 1), ('lora_unet_blocks_0_attn_qkv_proj.alpha', 1), ('lora_unet_blocks_0_attn_qkv_proj.lora_down.weight', 1), ('lora_unet_blocks_0_attn_qkv_proj.lora_up.weight', 1), ('lora_unet_blocks_0_mlp_fc1.alpha', 1), ('lora_unet_blocks_0_mlp_fc1.lora_down.weight', 1), ('lora_unet_blocks_0_mlp_fc1.lora_up.weight', 1), ('lora_unet_blocks_0_mlp_fc2.alpha', 1), ('lora_unet_blocks_0_mlp_fc2.lora_down.weight', 1), ('lora_unet_blocks_0_mlp_fc2.lora_up.weight', 1), ('lora_unet_blocks_10_attn_out_proj.alpha', 1), ('lora_unet_blocks_10_attn_out_proj.lora_down.weight', 1), ('lora_unet_blocks_10_attn_out_proj.lora_up.weight', 1), ('lora_unet_blocks_10_attn_qkv_proj.alpha', 1), ('lora_unet_blocks_10_attn_qkv_proj.lora_down.weight', 1), ('lora_unet_blocks_10_attn_qkv_proj.lora_up.weight', 1), ('lora_unet_blocks_10_mlp_fc1.alpha', 1), ('lora_unet_blocks_10_mlp_fc1.lora_down.weight', 1), ('lora_unet_blocks_10_mlp_fc1.lora_up.weight', 1), ('lora_unet_blocks_10_mlp_fc2.alpha', 1), ('lora_unet_blocks_10_mlp_fc2.lora_down.weight', 1), ('lora_unet_blocks_10_mlp_fc2.lora_up.weight', 1), ('lora_unet_blocks_11_attn_out_proj.alpha', 1), ('lora_unet_blocks_11_attn_out_proj.lora_down.weight', 1), ('lora_unet_blocks_11_attn_out_proj.lora_up.weight', 1), ('lora_unet_blocks_11_attn_qkv_proj.alpha', 1), ('lora_unet_blocks_11_attn_qkv_proj.lora_down.weight', 1), ('lora_unet_blocks_11_attn_qkv_proj.lora_up.weight', 1), ('lora_unet_blocks_11_mlp_fc1.alpha', 1), ('lora_unet_blocks_11_mlp_fc1.lora_down.weight', 1), ('lora_unet_blocks_11_mlp_fc1.lora_up.weight', 1), ('lora_unet_blocks_11_mlp_fc2.alpha', 1), ('lora_unet_blocks_11_mlp_fc2.lora_down.weight', 1), ('lora_unet_blocks_11_mlp_fc2.lora_up.weight', 1), ('lora_unet_blocks_12_attn_out_proj.alpha', 1), ('lora_unet_blocks_12_attn_out_proj.lora_down.weight', 1), ('lora_unet_blocks_12_attn_out_proj.lora_up.weight', 1), ('lora_unet_blocks_12_attn_qkv_proj.alpha', 1), ('lora_unet_blocks_12_attn_qkv_proj.lora_down.weight', 1), ('lora_unet_blocks_12_attn_qkv_proj.lora_up.weight', 1), ('lora_unet_blocks_12_mlp_fc1.alpha', 1), ('lora_unet_blocks_12_mlp_fc1.lora_down.weight', 1), ('lora_unet_blocks_12_mlp_fc1.lora_up.weight', 1), ('lora_unet_blocks_12_mlp_fc2.alpha', 1), ('lora_unet_blocks_12_mlp_fc2.lora_down.weight', 1), ('lora_unet_blocks_12_mlp_fc2.lora_up.weight', 1), ('lora_unet_blocks_13_attn_out_proj.alpha', 1), ('lora_unet_blocks_13_attn_out_proj.lora_down.weight', 1), ('lora_unet_blocks_13_attn_out_proj.lora_up.weight', 1), ('lora_unet_blocks_13_attn_qkv_proj.alpha', 1), ('lora_unet_blocks_13_attn_qkv_proj.lora_down.weight', 1), ('lora_unet_blocks_13_attn_qkv_proj.lora_up.weight', 1), ('lora_unet_blocks_13_mlp_fc1.alpha', 1), ('lora_unet_blocks_13_mlp_fc1.lora_down.weight', 1), ('lora_unet_blocks_13_mlp_fc1.lora_up.weight', 1), ('lora_unet_blocks_13_mlp_fc2.alpha', 1), ('lora_unet_blocks_13_mlp_fc2.lora_down.weight', 1), ('lora_unet_blocks_13_mlp_fc2.lora_up.weight', 1), ('lora_unet_blocks_14_attn_out_proj.alpha', 1), ('lora_unet_blocks_14_attn_out_proj.lora_down.weight', 1), ('lora_unet_blocks_14_attn_out_proj.lora_up.weight', 1), ('lora_unet_blocks_14_attn_qkv_proj.alpha', 1), ('lora_unet_blocks_14_attn_qkv_proj.lora_down.weight', 1), ('lora_unet_blocks_14_attn_qkv_proj.lora_up.weight', 1), ('lora_unet_blocks_14_mlp_fc1.alpha', 1), ('lora_unet_blocks_14_mlp_fc1.lora_down.weight', 1), ('lora_unet_blocks_14_mlp_fc1.lora_up.weight', 1), ('lora_unet_blocks_14_mlp_fc2.alpha', 1), ('lora_unet_blocks_14_mlp_fc2.lora_down.weight', 1), ('lora_unet_blocks_14_mlp_fc2.lora_up.weight', 1), ('lora_unet_blocks_15_attn_out_proj.alpha', 1), ('lora_unet_blocks_15_attn_out_proj.lora_down.weight', 1), ('lora_unet_blocks_15_attn_out_proj.lora_up.weight', 1), ('lora_unet_blocks_15_attn_qkv_proj.alpha', 1), ('lora_unet_blocks_15_attn_qkv_proj.lora_down.weight', 1), ('lora_unet_blocks_15_attn_qkv_proj.lora_up.weight', 1), ('lora_unet_blocks_15_mlp_fc1.alpha', 1), ('lora_unet_blocks_15_mlp_fc1.lora_down.weight', 1), ('lora_unet_blocks_15_mlp_fc1.lora_up.weight', 1), ('lora_unet_blocks_15_mlp_fc2.alpha', 1), ('lora_unet_blocks_15_mlp_fc2.lora_down.weight', 1), ('lora_unet_blocks_15_mlp_fc2.lora_up.weight', 1), ('lora_unet_blocks_16_attn_out_proj.alpha', 1), ('lora_unet_blocks_16_attn_out_proj.lora_down.weight', 1), ('lora_unet_blocks_16_attn_out_proj.lora_up.weight', 1), ('lora_unet_blocks_16_attn_qkv_proj.alpha', 1), ('lora_unet_blocks_16_attn_qkv_proj.lora_down.weight', 1), ('lora_unet_blocks_16_attn_qkv_proj.lora_up.weight', 1)]
pi_h3_1_5_2step_adapter.safetensors 358
[('transformer_blocks.N.adaln_proj.linear.weight', 50), ('transformer_blocks.N.attn.to_out.0.lora_A.weight', 50), ('transformer_blocks.N.attn.to_out.0.lora_B.weight', 50), ('transformer_blocks.N.ff.net.0.proj.lora_A.weight', 50), ('transformer_blocks.N.ff.net.0.proj.lora_B.weight', 50), ('transformer_blocks.N.ff.net.2.lora_A.weight', 50), ('transformer_blocks.N.ff.net.2.lora_B.weight', 50), ('__metadata__', 1), ('audio_proj_out.bias', 1), ('audio_proj_out.weight', 1), ('norm_out.linear.bias', 1), ('norm_out.linear.weight', 1), ('norm_out.norm.weight', 1), ('proj_out.bias', 1), ('proj_out.weight', 1)]
base_hdr.json 932
[('blocks.N.attn.out_proj.weight_scale', 50), ('blocks.N.attn.qkv_proj.weight_scale', 50), ('blocks.N.mlp.fc1.weight_scale', 50), ('blocks.N.mlp.fc2.weight_scale', 50), ('blocks.N.attn.k_norm.weight', 50), ('blocks.N.attn.q_norm.weight', 50), ('blocks.N.norm1.weight', 50), ('blocks.N.norm2.weight', 50), ('blocks.N.adaln_proj.linear.bias', 50), ('blocks.N.adaln_proj.linear.weight', 50), ('blocks.N.attn.out_proj.weight', 50), ('blocks.N.attn.qkv_proj.weight', 50), ('blocks.N.mlp.fc1.weight', 50), ('blocks.N.mlp.fc2.weight', 50), ('blocks.N.attn.out_proj.comfy_quant', 50), ('blocks.N.attn.qkv_proj.comfy_quant', 50), ('blocks.N.mlp.fc1.comfy_quant', 50), ('blocks.N.mlp.fc2.comfy_quant', 50), ('token_refiner.blocks.N.attn.k_norm.weight', 2), ('token_refiner.blocks.N.attn.out_proj.weight', 2), ('token_refiner.blocks.N.attn.q_norm.weight', 2), ('token_refiner.blocks.N.attn.qkv_proj.weight', 2), ('token_refiner.blocks.N.mlp.fc1.weight', 2), ('token_refiner.blocks.N.mlp.fc2.weight', 2), ('token_refiner.blocks.N.norm1.weight', 2), ('token_refiner.blocks.N.norm2.weight', 2), ('adaln_t_table', 1), ('audio_patch_proj.bias', 1), ('audio_patch_proj.weight', 1), ('final_layer.audio_out.bias', 1), ('final_layer.audio_out.weight', 1), ('final_layer.video_out.bias', 1), ('final_layer.video_out.weight', 1), ('rope.inv_freq', 1), ('video_patch_proj.bias', 1), ('video_patch_proj.weight', 1), ('condition_proj.bias', 1), ('condition_proj.weight', 1), ('final_layer.norm.weight', 1), ('token_refiner.final_norm.weight', 1), ('final_layer.adaln_proj.linear.bias', 1), ('final_layer.adaln_proj.linear.weight', 1)]

codex
The shutdown caller reaches the new lock assertion without holding the mutex. I also found samplers that call the denoiser twice per step. I’m checking the remaining lock paths and comparing the installed adapter headers and workflow defaults with upstream.
exec
/bin/bash -c "cd /mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src && grep -rnE 'void convert\\(|void dequantize_int8_convrot\\(|void quantize_int8_convrot_weight\\(|fp8::QWeight|add_lora|convrot_weight' kernels models/h3 | head -85; grep -n 'engines\\|vbvr\\|sparse\\|adapter\\|loras' /mnt/6tb/daraskDSH/README.md | tail -75" in /mnt/6tb
exec
/bin/bash -c "cd /mnt/6tb/nvdriver && grep -nE 'r595_latch_recovery|fn retire_r595|fn park_r595|R595BootClaim|session|nv_rs_rm_api_lock' src/nvidia/kernel/gsp_bringup.rs | grep -E '"'^[0-9]+:.*(fn |let _|::take|pool'"\\.sessions)' | tail -75 && grep -A42 -n 'fn gpu_release_with' src/nvidia/src/rmapi/node.rs && grep -nE 'runtime_stop\\(|runtime_start\\(|runtime_parked' kernel-open/nvidia/gpu_owner.c | tail -44" in /mnt/6tb
 succeeded in 0ms:
kernels/ops.cu:364:void convert(const void* x, ccuda_dtype xt, void* y, ccuda_dtype yt, size_t n, cudaStream_t s) {
kernels/ops.h:10:void convert(const void* x, ccuda_dtype xt, void* y, ccuda_dtype yt, size_t n, cudaStream_t s = st());
models/h3/kitchen.cu:35:void launch_rotate_int8_convrot_weight_kernel(const void* input, void* output, int64_t num_rows, int64_t num_cols,
models/h3/kitchen.cu:91:void dequantize_int8_convrot(const int8_t* w, const float* w_scale, int64_t N, int64_t K, bf16* out, cudaStream_t st) {
models/h3/kitchen.cu:96:void quantize_int8_convrot_weight(const bf16* w, int64_t N, int64_t K, int8_t* q, float* scale, cudaStream_t st) {
models/h3/kitchen.cu:98:  launch_rotate_int8_convrot_weight_kernel(w, rot.data(), N, K, 256, kBF16, kBF16, st);
models/h3/lora.cu:102:    l->q8 = fp8::QWeight{};
models/h3/lora.cu:166:        h3k::quantize_int8_convrot_weight(w.ptr<bf16>(), O, I, l->w.ptr<int8_t>(), l->scale.ptr<float>(), st());
models/h3/lora.cu:170:      l->q8 = fp8::QWeight{};
models/h3/kitchen/int8_linear.cu:1820:void launch_rotate_int8_convrot_weight_kernel(
models/h3/kitchen.h:28:void dequantize_int8_convrot(const int8_t* w, const float* w_scale, int64_t N, int64_t K, bf16* out,
models/h3/kitchen.h:31:void quantize_int8_convrot_weight(const bf16* w, int64_t N, int64_t K, int8_t* q, float* scale,
models/h3/dit.h:21:  mutable fp8::QWeight q8;  // MXFP8 copy of a BF16 weight (fp8 runs), made on first use, dropped when w changes
17:| `loras/` | LoRAの実体。**モデル別に分ける**（下記） |
25:loras/
32:- 指定名は `loras/` からの相対名です。例：`anima/trained/@darask.safetensors`
34:- 互換用に `models/loras -> ../loras` のリンクがあります。
41:harness/bin/dsh loras      # LoRA一覧（モデル別）

 succeeded in 0ms:
1617:    fn has_session(&self, gpu_id: u32) -> bool {
1763:fn r595_latch_recovery(gpu_id: u32) {
1800:fn park_r595(gpu_id: u32, ws: HeapWorkspace, dma: LinuxDma, reset_required: bool) {
1823:pub fn has_active_session(gpu_id: u32) -> bool {
1830:pub fn has_session_for(gpu_id: u32) -> bool {
1835:pub fn any_active_session() -> bool {
1869:pub fn run_gsp_live_session(pci: *mut c_void) {
1874:        fn nv_rs_rm_api_lock();
1905:pub unsafe fn teardown_all_gsp_sessions() {
1908:    for session in pool.sessions.iter_mut() {
2301:fn retire_r595(gpu_id: u32, pci: *mut c_void, mut ws: HeapWorkspace, mut dma: LinuxDma) -> bool {
2468:    fn nv_rs_rmapi_session_lock();
2469:    fn nv_rs_rmapi_session_unlock();
2470:    fn nv_rs_rmapi_session_assert_held();
2834:        if !pool.sessions.iter().any(|s| !s.active) {
3304:fn install_r595_session(
3316:    let Some(slot) = pool.sessions.iter_mut().find(|s| !s.active) else {
3387:        let Some(claim) = R595BootClaim::take() else {
3597:                        let _ = session.engine.rpc_call(
1787:    pub fn gpu_release_with(&mut self, os: &mut dyn OsMemory, minor: u32) -> usize {
1788-        self.gpu_release_full(os, &mut NoEngine, minor)
1789-    }
1790-
1791-    /// [`Self::gpu_release_with`] with the hardware side of the channel classes.
1792-    pub fn gpu_release_full(
1793-        &mut self,
1794-        os: &mut dyn OsMemory,
1795-        engine: &mut dyn Engine,
1796-        minor: u32,
1797-    ) -> usize {
1798-        let instance = self
1799-            .gpus
1800-            .gpu_id_of_minor(minor)
1801-            .and_then(|gpu_id| self.gpus.instance_of(gpu_id));
1802-        let Some(gpu_id) = self.gpus.release(minor) else {
1803-            return 0;
1804-        };
1805-        // The original's shutdown ends in gpuStateDestroy, which empties the control cache
1806-        // of the GPU instance.
1807-        if let Some(instance) = instance {
1808-            self.cache.flush(instance as u8);
1809-        }
1810-        self.detach_full(os, engine, gpu_id)
1811-    }
1812-
1813-    /// Frees the devices bound to `gpu_id` (the GPU is going away).
1814-    pub fn detach(&mut self, gpu_id: u32) -> usize {
1815-        self.detach_with(&mut NoOs, gpu_id)
1816-    }
1817-
1818-    /// [`Self::detach`] with the operating-system side of memory objects.
1819-    pub fn detach_with(&mut self, os: &mut dyn OsMemory, gpu_id: u32) -> usize {
1820-        self.detach_full(os, &mut NoEngine, gpu_id)
1821-    }
1822-
1823-    /// [`Self::detach_with`] with the hardware side of the channel classes.
1824-    pub fn detach_full(
1825-        &mut self,
1826-        os: &mut dyn OsMemory,
1827-        engine: &mut dyn Engine,
1828-        gpu_id: u32,
1829-    ) -> usize {
39:    bool runtime_parked;
183:    if (!owner->runtime_parked) {
219:    if (!owner->runtime_parked) {
220:        owner->runtime_parked = true;
258:    return owner && READ_ONCE(owner->runtime_parked) && !READ_ONCE(owner->runtime_stop_req);
296:    if (!owner || !owner->runtime_parked || READ_ONCE(owner->runtime_stop_req))
325:    if (!owner || !owner->runtime_parked || READ_ONCE(owner->runtime_stop_req))
337:int nv_rs_gpu_owner_runtime_start(struct nv_rs_gpu_owner *owner)
355:    owner->runtime_parked = false;
397:void nv_rs_gpu_owner_runtime_stop(struct nv_rs_gpu_owner *owner)
408:        owner->runtime_parked = false;

exec
/bin/bash -c "cd /mnt/6tb/daraskDSH && ls plugins/deepseek-gen && grep -nEi 'full|turbo|block_cache|vbvr|shift_video|sla_keep|dense_first|engine|loras|negative_prompt|cfg' plugins/deepseek-gen/{plugin.yaml,src/*.py,README.md} 2>/dev/null | head -170" in /mnt/6tb
exec
/bin/bash -c "cd /tmp/claude-1000/-mnt-6tb-nvdriver/1a833801-850e-4e84-ae13-d90ee6f3a96a/scratchpad/ext && nl -ba NoiraDEVILNodes/NoiraDEVIL_H3_HyperDriveV4/__init__.py | sed -n '40,170p' && grep -nEi 'denoise|sigma|percent' NoiraDEVILNodes/NoiraDEVIL_H3_HyperDriveV4/__init__.py | tail -70 && grep -rnE 'def patch_model_with_adapter|strength|alpha.*rank' ComfyUI-piFlow/*util*.py" in /mnt/6tb
 succeeded in 0ms:
README.md
engine
plugin.yaml
src
plugins/deepseek-gen/plugin.yaml:5:entry: engine/build/dsh-gen   # native C++20 / CUDA 13 engine; build: make -C engine -j16
plugins/deepseek-gen/plugin.yaml:8:  - anima image            # Qwen3-0.6B + Anima DiT + Qwen-Image VAE, er_sde / simple, 34 steps, cfg 4.5
plugins/deepseek-gen/plugin.yaml:9:  - h3 video t2v / i2v / ref  # default engine pi-H3 1.5 (2/4 steps, official FL2VA base + LakonLab adapter); turbo = 10Eros 8 step
plugins/deepseek-gen/plugin.yaml:11:loras: loras/<model>/<trained|external>/<name>.safetensors
plugins/deepseek-gen/src/main.py:2:"""deepseek-gen job intake: validate a job JSON, resolve LoRAs by model,
plugins/deepseek-gen/src/main.py:6:           loras: [{name: "anima/trained/x.safetensors", strength: 1.0}], seed, size}
plugins/deepseek-gen/src/main.py:7:LoRA names are relative to loras/ and MUST start with the model folder
plugins/deepseek-gen/src/main.py:8:(owner rule 2026-12-03: LoRAs are split by model first).
plugins/deepseek-gen/src/main.py:26:    for lora in job.get("loras", []):
plugins/deepseek-gen/src/main.py:29:            errs.append(f"lora {name!r} must live under loras/{model}/ (split-by-model rule)")
plugins/deepseek-gen/src/main.py:30:        elif not (ROOT / "loras" / name).is_file():
plugins/deepseek-gen/src/main.py:31:            avail = sorted(str(p.relative_to(ROOT / 'loras')) for p in (ROOT / 'loras' / model).rglob('*.safetensors')) if (ROOT / 'loras' / model).exists() else []
plugins/deepseek-gen/src/main.py:33:        if len(job.get("loras", [])) > 4:
plugins/deepseek-gen/src/main.py:34:            errs.append("at most 4 LoRAs per job")

 exited 2 in 0ms:
    40	        self.state.reset()
    41	        self.adaln.reset()
    42	        self.signature=self.previous_sigma=None
    43	        self.calls=self.hits=0
    44	        self.hit_seconds=self.full_seconds=0.0
    45	        self.warned=False
    46	        try:
    47	            return executor(*args,**kwargs)
    48	        finally:
    49	            LOG.info("NoiraDEVIL V4: hits=%d/%d; full=%d; skipped tail groups=%d; full block time=%.2fs, hit block time=%.2fs",
    50	                     self.hits,self.calls,self.calls-self.hits,self.hits,self.full_seconds,self.hit_seconds)
    51	            LOG.info("NoiraDEVIL V4 AdaLN: schedule hits=%d, misses=%d, disabled=%s",self.adaln.hits,self.adaln.misses,self.adaln.disabled)
    52	            self.state.reset()
    53	            self.adaln.reset()
    54	            self.owner=None
    55	
    56	    def bypass(self,reason):
    57	        self.state.reset()
    58	        self.adaln.reset()
    59	        self.signature=self.previous_sigma=None
    60	        if not self.warned:
    61	            LOG.warning("NoiraDEVIL V4 native bypass: %s",reason)
    62	            self.warned=True
    63	
    64	    def diffusion(self,executor,*args,**kwargs):
    65	        if self.owner!=threading.get_ident():
    66	            return executor(*args,**kwargs)
    67	        model=executor.class_obj
    68	        if type(model) is not h3.MiniMaxH3Model or len(model.blocks)!=50:
    69	            self.bypass("only native 50-block H3 AV")
    70	            return executor(*args,**kwargs)
    71	        if kwargs.get("denoise_mask") is not None or kwargs.get("audio_denoise_mask") is not None:
    72	            self.bypass("masked sampling")
    73	            return executor(*args,**kwargs)
    74	        if getattr(model,"use_adaln_curves",False) or model.final_layer.pdd_steps!=1:
    75	            self.bypass("pruned or PDD model")
    76	            return executor(*args,**kwargs)
    77	        original=model._run_blocks
    78	        if getattr(original,"__func__",None) is not h3.MiniMaxH3Model._run_blocks:
    79	            self.bypass("another block-loop patch")
    80	            return executor(*args,**kwargs)
    81	        sigma=float(args[1].flatten()[0].item())/1000.0
    82	        def scoped(h,t_emb,mod_segments,layout,opts):
    83	            if pf.malloc_graph_enabled(h.device) or pf.malloc_graph_recording():
    84	                self.bypass("use NoiraDEVIL CACHE SAFE TEST launcher (compiler disabled)")
    85	                return original(h,t_emb,mod_segments,layout,opts)
    86	            if opts.get("patches_replace",{}).get("dit",{}):
    87	                self.bypass("another DiT replacement")
    88	                return original(h,t_emb,mod_segments,layout,opts)
    89	            if any(k not in {"text","audio","video"} for _,_,k in layout.segments):
    90	                self.bypass("reference latent layout")
    91	                return original(h,t_emb,mod_segments,layout,opts)
    92	            if h.device.type!="cuda" or h.dtype!=torch.bfloat16:
    93	                self.bypass("CUDA BF16 required")
    94	                return original(h,t_emb,mod_segments,layout,opts)
    95	            sigmas=opts.get("sample_sigmas")
    96	            if not isinstance(sigmas,torch.Tensor) or sigmas.ndim!=1 or len(sigmas)<3:
    97	                self.bypass("missing sampler schedule")
    98	                return original(h,t_emb,mod_segments,layout,opts)
    99	            # One CFG stream only; UUIDs distinguish conditioning when supplied.
   100	            cond=tuple(opts.get("cond_or_uncond") or ())
   101	            uuids=tuple(str(u) for u in (opts.get("uuids") or ()))
   102	            if len(cond)>1:
   103	                self.bypass("multiple CFG streams")
   104	                return original(h,t_emb,mod_segments,layout,opts)
   105	            sig=(tuple(layout.signature),tuple(layout.segments),tuple(h.shape),h.dtype,h.device,cond,uuids)
   106	            if self.signature!=sig or (self.previous_sigma is not None and sigma>=self.previous_sigma-1e-7):
   107	                self.state.reset()
   108	            self.signature=sig
   109	            self.previous_sigma=sigma
   110	            # Force first/last schedule positions to be full, independent of the window.
   111	            last=float(sigmas[-2].item())
   112	            eligible=self.end<=sigma<=self.start and sigma>last+1e-6
   113	            packed=self.adaln.get(model,t_emb,layout,opts)
   114	            started=time.perf_counter()
   115	            rope=h3.rope_rotation_table(model.rope_freqs(layout.position_ids,h.device),h.dtype)
   116	            def run_group(blocks,x,offset):
   117	                # Supply native prefetch a list of the original non-AdaLN children.
   118	                # No mutation of model registration, _v_block, weights, or allocator internals.
   119	                cached=None if packed is None else packed[offset:offset+len(blocks)].to(x.device)
   120	                roots=list(blocks) if cached is None else filtered_prefetch(blocks)
   121	                queue=pf.make_prefetch_queue(roots,x.device,opts)
   122	                for i,block in enumerate(blocks,offset):
   123	                    pf.prefetch_queue_pop(queue,x.device,block,malloc_scope="block")
   124	                    opts["block_index"]=i
   125	                    if cached is None:
   126	                        x=block(x,t_emb,mod_segments,rope,transformer_options=opts)
   127	                    else:
   128	                        with cached_forward(block.adaln_proj,cached[i-offset]):
   129	                            x=block(x,t_emb,mod_segments,rope,transformer_options=opts)
   130	                pf.prefetch_queue_pop(queue,x.device,None,malloc_scope="block")
   131	                # Native pop drains the pinned head. Remove only a successfully
   132	                # drained queue by identity. On failure native cleanup owns it.
   133	                if queue is not None:
   134	                    for idx,q in enumerate(pf.PREFETCH_QUEUES):
   135	                        if q is queue:
   136	                            del pf.PREFETCH_QUEUES[idx]
   137	                            break
   138	                return x
   139	            output,hit,score=dispatch(list(model.blocks),h,run_group,self.state,eligible,layout.segments,layout.signature[1])
   140	            opts["block_index"]=len(model.blocks)-1
   141	            self.calls+=1
   142	            self.hits+=int(hit)
   143	            elapsed=time.perf_counter()-started
   144	            if hit:self.hit_seconds+=elapsed
   145	            else:self.full_seconds+=elapsed
   146	            if self.verbose:
   147	                LOG.info("NoiraDEVIL V4 %d: %s score=%s block_loop=%.2fs; tail_enqueued=%s",
   148	                         self.calls,"HIT" if hit else "FULL","n/a" if score is None else f"{score:.5f}",elapsed,not hit)
   149	            return output
   150	        # Retain native _forward, audio scaling, final layer and output conversion.
   151	        model._run_blocks=scoped
   152	        try:
   153	            return executor(*args,**kwargs)
   154	        finally:
   155	            del model._run_blocks
   156	
   157	class NoiraDEVILH3HyperDriveV4:
   158	    @classmethod
   159	    def INPUT_TYPES(cls):
   160	        return {"required":{
   161	            "model":("MODEL",),
   162	            "threshold":("FLOAT",{"default":0.15,"min":0.0,"max":0.5,"step":0.01}),
   163	            "start_percent":("FLOAT",{"default":0.08,"min":0.0,"max":1.0,"step":0.01}),
   164	            "end_percent":("FLOAT",{"default":0.92,"min":0.0,"max":1.0,"step":0.01}),
   165	            "max_consecutive_hits":("INT",{"default":4,"min":1,"max":12}),
   166	            "temporal_guard":("BOOLEAN",{"default":True}),
   167	            "verbose":("BOOLEAN",{"default":True}),
   168	        }}
   169	    RETURN_TYPES=("MODEL",)
   170	    FUNCTION="apply"
26:        self.start=float(model_sampling.percent_to_sigma(start))
27:        self.end=float(model_sampling.percent_to_sigma(end))
31:        self.previous_sigma=None
42:        self.signature=self.previous_sigma=None
59:        self.signature=self.previous_sigma=None
71:        if kwargs.get("denoise_mask") is not None or kwargs.get("audio_denoise_mask") is not None:
81:        sigma=float(args[1].flatten()[0].item())/1000.0
95:            sigmas=opts.get("sample_sigmas")
96:            if not isinstance(sigmas,torch.Tensor) or sigmas.ndim!=1 or len(sigmas)<3:
106:            if self.signature!=sig or (self.previous_sigma is not None and sigma>=self.previous_sigma-1e-7):
109:            self.previous_sigma=sigma
111:            last=float(sigmas[-2].item())
112:            eligible=self.end<=sigma<=self.start and sigma>last+1e-6
163:            "start_percent":("FLOAT",{"default":0.08,"min":0.0,"max":1.0,"step":0.01}),
164:            "end_percent":("FLOAT",{"default":0.92,"min":0.0,"max":1.0,"step":0.01}),
172:    def apply(self,model,threshold,start_percent,end_percent,max_consecutive_hits,temporal_guard,verbose):
173:        if start_percent>=end_percent:
189:        state=Session(threshold,start_percent,end_percent,max_consecutive_hits,temporal_guard,verbose,model.get_model_object("model_sampling"))
grep: ComfyUI-piFlow/*util*.py: No such file or directory

exec
/bin/bash -c "cd /tmp/claude-1000/-mnt-6tb-nvdriver/1a833801-850e-4e84-ae13-d90ee6f3a96a/scratchpad/ext/ComfyUI-piFlow && grep -rnE 'def patch_model_with_adapter|def load_adapter_module|\\(\"set\",|\"set\":' --include='*.py' . && grep -nE 'qkv|Lora|alpha|strength|add_patches' lakonlab_helpers.py 2>/dev/null | tail -80" in /mnt/6tb
 succeeded in 0ms:
./modules/loader_utils.py:526:def load_adapter_module(module, sd):
./modules/loader_utils.py:544:def patch_model_with_adapter(model, adapter_sd, key_mapping, adapter_strength=1.0):
./modules/loader_utils.py:591:    model.add_patches({"diffusion_model." + key: ("set", (value,)) for key, value in sd.items()}, 1.0)

exec
/bin/bash -c "cd /mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src && nl -ba kernels/ops.cu | sed -n '354,395p'; nl -ba dsh_gen.cu | sed -n '397,431p'; grep -nEi 'simple|flow' sampling/sampling.cu | head -40; grep -nE 'struct Fbc|temporal|has_audio' models/h3/dit.h; grep -rnEi 'dsh-gen|h3.*50.step|block_cache|engine.*turbo|engine.*pi' /mnt/6tb/daraskDSH/harness/{bin,config} /mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/README* 2>/dev/null | head -60" in /mnt/6tb
 succeeded in 0ms:
   354	  oihw_k<<<nb(n), 256, 0, st()>>>(x, y, O, I, KH, KW, n);
   355	}
   356	template <class T> void pad_rb(const T* x, T* y, int B, int H, int W, int C) {
   357	  size_t n = (size_t)B * (H + 1) * (W + 1) * C;
   358	  pad_rb_k<<<nb(n), 256, 0, st()>>>(x, y, H, W, C, n);
   359	}
   360	template <class T> void softmax_rows(const float* x, T* y, int rows, int cols) {
   361	  softmax_k<<<rows, 512, 0, st()>>>(x, y, cols);
   362	}
   363	
   364	void convert(const void* x, ccuda_dtype xt, void* y, ccuda_dtype yt, size_t n, cudaStream_t s) {
   365	  PROF("elem convert");
   366	  if (!n) return;
   367	#define CV(A, TA, B, TB) \
   368	  if (xt == A && yt == B) return convert_k<TA, TB><<<nb(n), 256, 0, s>>>((const TA*)x, (TB*)y, n);
   369	  CV(CCUDA_F32, float, CCUDA_F16, __half) CV(CCUDA_F32, float, CCUDA_BF16, bf16) CV(CCUDA_F16, __half, CCUDA_F32, float)
   370	  CV(CCUDA_F16, __half, CCUDA_BF16, bf16) CV(CCUDA_BF16, bf16, CCUDA_F32, float) CV(CCUDA_BF16, bf16, CCUDA_F16, __half)
   371	#undef CV
   372	  if (xt == yt) {
   373	    CK(cudaMemcpyAsync(y, x, n * dtype_size(xt), cudaMemcpyDeviceToDevice, s));
   374	    return;
   375	  }
   376	  fail("convert: unsupported dtype pair");
   377	}
   378	
   379	Tensor to_dtype(const Tensor& x, ccuda_dtype dt) {
   380	  if (x.dtype == dt) return x;
   381	  Tensor y = Tensor::empty(x.shape, dt);
   382	  convert(x.data(), x.dtype, y.data(), dt, x.numel());
   383	  return y;
   384	}
   385	
   386	template <class T> void layer_norm(const T* x, const T* w, const T* b, T* y, int rows, int D, float eps) {
   387	  PROF("ln " + std::to_string(rows) + "x" + std::to_string(D));
   388	  if constexpr (sizeof(T) == 2) {
   389	    if (D % 8 == 0 && D <= 2048) {
   390	      unsigned g = (unsigned)((rows + 3) / 4);
   391	      int nv = (D + 255) / 256;
   392	      if (nv <= 1) return layer_norm_vec_k<T, 1><<<g, 128, 0, st()>>>(x, w, b, y, rows, D, eps);
   393	      if (nv <= 2) return layer_norm_vec_k<T, 2><<<g, 128, 0, st()>>>(x, w, b, y, rows, D, eps);
   394	      if (nv <= 4) return layer_norm_vec_k<T, 4><<<g, 128, 0, st()>>>(x, w, b, y, rows, D, eps);
   395	      return layer_norm_vec_k<T, 8><<<g, 128, 0, st()>>>(x, w, b, y, rows, D, eps);
   397	constexpr const char* kPh3Te = "p-h3-image_text_encoder_int8_convrot.safetensors";
   398	constexpr const char* kPh3Vae = "p-h3-image_vae_int8_convrot.safetensors";
   399	const std::vector<float> kPh3Sigmas = {1.0f, 0.984753f, 0.967905f, 0.951688f, 0.925372f, 0.881923f, 0.810083f, 0.528718f, 0.0f};
   400	constexpr int kFps = 24, kAudioFps = 40;
   401	
   402	std::shared_ptr<h3::Model> h3_dit(const std::string& p) {
   403	  return resident<h3::Model>("h3-dit:" + p, file_size(p), [&] {
   404	    STFile f(p);
   405	    return h3::Model::load(f);
   406	  });
   407	}
   408	// The single-frame 3D-CNN encoder of a VAE file (H3 video VAE or P-H3 VAE): keyframes, references, edit inputs.
   409	std::shared_ptr<ph3::Vae> ph3_vae(const std::string& p, bool decoder = true) {
   410	  return resident<ph3::Vae>(std::string(decoder ? "ph3-vae:" : "vae-enc:") + p, decoder ? file_size(p) : (1ull << 30), [&] {
   411	    STFile f(p);
   412	    auto v = std::make_shared<ph3::Vae>();
   413	    v->load(f, decoder);
   414	    return v;
   415	  });
   416	}
   417	// F32 [h, w, 3] picture → normalized latent F32 [24, 1, h/16, w/16]
   418	Tensor encode_latent(const ph3::Vae& vae, const Tensor& img, bool sample_posterior) {
   419	  if (!vae.has_encoder()) fail("this VAE file has no encoder");
   420	  Tensor z = vae.encode(img, sample_posterior);  // [h, w, 24]
   421	  const int h = (int)z.dim(0), w = (int)z.dim(1);
   422	  Tensor r = Tensor::empty({24, 1, h, w}, CCUDA_F32);
   423	  hwc_to_chw_k<<<nb((size_t)h * w * 24), 256, 0, st()>>>(z.ptr<float>(), r.ptr<float>(), 24, (size_t)h * w);
   424	  return r;
   425	}
   426	
   427	// frames 17k+5 at 24 fps → (frame count, latent frames, audio latent frames)
   428	void temporal_shape(int length, int& frames, int& latent_t, int& audio_t) {
   429	  frames = std::max(5, length);
   430	  while (frames % 17 != 5) frames++;
   431	  latent_t = frames <= 5 ? 2 : ((frames - 5) / 17) * 5 + 2;
9:const std::vector<std::string> kSchedulerNames = {"simple", "sgm_uniform", "karras", "exponential", "ddim_uniform",
25:void DiscreteSchedule::init_flow(float sh, float mult, int steps) {
26:  flow = true, shift = sh, multiplier = mult;
36:  if (flow) return sigma * multiplier;
48:  if (flow) {
116:  if (sch == "simple") {
412:    bool flow = ms && ms->flow;
413:    if (flow && s.size() > 1 && s[0] >= 1.f) s[0] = ms->sigma((1.f - 1e-4f) * ms->multiplier);  // offset_first_sigma_for_snr
416:      // er_lambda = exp(-half_log_snr): flow sigma/(1-sigma), eps sigma
417:      lam[i] = flow ? s[i] / (1.f - s[i]) : s[i];
37:  bool has_audio = true;
122:  // over the whole sequence, the audio rows and every latent frame of the video (temporal guard), stays within
126:  struct Fbc {
127:    bool on = false, eligible = false, temporal = true;
/mnt/6tb/daraskDSH/harness/config/plugins.yaml:5:    enabled: true    # native engine plugins/deepseek-gen/engine (dsh-gen), run by automation-gateway

exec
/bin/bash -c "cd /mnt/6tb/nvdriver && nl -ba kernel-open/nvidia/gpu_owner.c | sed -n '334,414p'; grep -rn 'nv_rs_gpu_owner_runtime_stop(' --include='*.c' kernel-open; grep -rn 'fn with_open_power\\|fn lock_register_io\\|struct LockedGpuRegisters\\|fn acquire.*ApiGuard' src/nvidia/kernel | head -55; grep -rn 'nv_rs_rmapi_node_exit(' kernel-open --include='*.c'" in /mnt/6tb
 succeeded in 0ms:
   334	    return owner->runtime_gr_reset_rc;
   335	}
   336	
   337	int nv_rs_gpu_owner_runtime_start(struct nv_rs_gpu_owner *owner)
   338	{
   339	    struct task_struct *task;
   340	    int err, slot = -1, i;
   341	    if (!owner || !runtime_engines)
   342	        return 0;
   343	    mutex_lock(&owner->runtime_lock);
   344	    if (owner->runtime_started) {
   345	        err = owner->runtime_error;
   346	        mutex_unlock(&owner->runtime_lock);
   347	        return err;
   348	    }
   349	    init_completion(&owner->runtime_ready);
   350	    init_completion(&owner->runtime_stop);
   351	    init_completion(&owner->runtime_stopped);
   352	    init_completion(&owner->runtime_gr_reset_done);
   353	    init_completion(&owner->runtime_hshub_done);
   354	    init_waitqueue_head(&owner->runtime_wq);
   355	    owner->runtime_parked = false;
   356	    owner->runtime_stop_req = false;
   357	    owner->runtime_gr_reset_req = false;
   358	    owner->runtime_gr_reset_rc = 0;
   359	    owner->runtime_error = 0;
   360	    mutex_lock(&runtime_owner_lock);
   361	    for (i = 0; i < NV_RS_MAX_RUNTIME_OWNERS; i++) {
   362	        if (nv_rs_runtime_owners[i] == owner) {
   363	            slot = i;
   364	            break;
   365	        }
   366	        if (slot < 0 && !nv_rs_runtime_owners[i])
   367	            slot = i;
   368	    }
   369	    if (slot < 0) {
   370	        mutex_unlock(&runtime_owner_lock);
   371	        mutex_unlock(&owner->runtime_lock);
   372	        return -ENOSPC;
   373	    }
   374	    nv_rs_runtime_owners[slot] = owner;
   375	    mutex_unlock(&runtime_owner_lock);
   376	    task = kthread_run(runtime_kthread_fn, owner, "nvidia_rs_rt%d", slot);
   377	    if (IS_ERR(task)) {
   378	        mutex_lock(&runtime_owner_lock);
   379	        if (nv_rs_runtime_owners[slot] == owner)
   380	            nv_rs_runtime_owners[slot] = NULL;
   381	        mutex_unlock(&runtime_owner_lock);
   382	        err = PTR_ERR(task);
   383	        mutex_unlock(&owner->runtime_lock);
   384	        return err;
   385	    }
   386	    wait_for_completion(&owner->runtime_ready);
   387	    err = owner->runtime_error;
   388	    if (err) {
   389	        wait_for_completion(&owner->runtime_stopped);
   390	    } else {
   391	        owner->runtime_started = true;
   392	    }
   393	    mutex_unlock(&owner->runtime_lock);
   394	    return err;
   395	}
   396	
   397	void nv_rs_gpu_owner_runtime_stop(struct nv_rs_gpu_owner *owner)
   398	{
   399	    if (!owner)
   400	        return;
   401	    mutex_lock(&owner->runtime_lock);
   402	    if (owner->runtime_started) {
   403	        WRITE_ONCE(owner->runtime_stop_req, true);
   404	        wake_up(&owner->runtime_wq);
   405	        complete(&owner->runtime_stop);
   406	        wait_for_completion(&owner->runtime_stopped);
   407	        owner->runtime_started = false;
   408	        owner->runtime_parked = false;
   409	    }
   410	    mutex_unlock(&owner->runtime_lock);
   411	}
   412	void nv_rs_bringup_note(struct nv_rs_pci *pci, u32 code, u32 value)
   413	{
   414	    dev_info(nv_rs_pci_device(pci), "bringup note %08x %08x\n", code, value);
kernel-open/nvidia/gpu_owner.c:397:void nv_rs_gpu_owner_runtime_stop(struct nv_rs_gpu_owner *owner)
kernel-open/nvidia/rmapi_node.c:1784:        nv_rs_gpu_owner_runtime_stop(owner);
kernel-open/nvidia/pci_driver.c:159:        nv_rs_gpu_owner_runtime_stop(owner);
kernel-open/nvidia/pci_driver.c:276:        nv_rs_gpu_owner_runtime_stop(owner);
src/nvidia/kernel/gpu.rs:456:    pub(crate) unsafe fn with_open_power<R>(&self, body: impl FnOnce() -> R) -> Result<R, i32> {
src/nvidia/kernel/gpu.rs:507:    pub unsafe fn lock_register_io(&self) -> Result<LockedGpuRegisters, i32> {
src/nvidia/kernel/gpu.rs:528:pub struct LockedGpuRegisters {
kernel-open/nvidia/rmapi_node.c:1915:void nv_rs_rmapi_node_exit(void)
kernel-open/nvidia/diagnostic.c:227:    if (status) { nv_rs_rmapi_node_exit(); goto fail_software_manager; }
kernel-open/nvidia/diagnostic.c:229:    if (status) { nv_rs_uvm_node_exit(); nv_rs_rmapi_node_exit(); goto fail_software_manager; }
kernel-open/nvidia/diagnostic.c:232:    if (status) { nv_rs_pci_driver_unregister(); nv_rs_uvm_node_exit(); nv_rs_rmapi_node_exit(); goto fail_software_manager; }
kernel-open/nvidia/diagnostic.c:248:    nv_rs_rmapi_node_exit();

exec
/bin/bash -c "cd /mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src && grep -rn 'struct JVal\\|parse_bool\\|JVal::BOOL\\|jbool(' . | head -65; grep -rnE 'sparse.*bool|block_cache|sla_keep_percent|edge_keep' /mnt/6tb/daraskDSH/plugins/deepseek-gen/engine --include='*.md' --include='*.json' --include='*.py' | head -90" in /mnt/6tb
 succeeded in 0ms:
./dsh_gen.cu:714:  r.o.push_back({"ok", jbool(true)});
./dsh_gen.cu:721:  return jobj({{"id", jstr(id)}, {"ok", jbool(false)}, {"error", jstr(msg)}});
./dsh_gen.cu:779:    reply(jobj({{"ready", jbool(true)}}));
./core/json.h:12:struct JVal {
./core/json.h:115:    } else if (!strncmp(p, "true", 4)) { v.t = JVal::BOOL; v.b = true; p += 4; }
./core/json.h:116:    else if (!strncmp(p, "false", 5)) { v.t = JVal::BOOL; v.b = false; p += 5; }
./core/json.h:148:inline JVal jbool(bool b) { JVal v; v.t = JVal::BOOL; v.b = b; return v; }
./core/json.h:164:    case JVal::BOOL: out += v.b ? "true" : "false"; break;

exec
/bin/bash -c "cd /mnt/6tb/nvdriver && grep -n 'LIVE_ENGINES\\|nv_rs_rmapi_escape\\|fn deactivate(&mut' src/nvidia/kernel/{rmapi_node,rmapi_engine}.rs | tail -65; grep -n -e 'call(.*node' -e 'nv_rs_rmapi_ioctl' -e 'nv_rs_rmapi_escape(' kernel-open/nvidia/rmapi_node.c | tail -50" in /mnt/6tb
 succeeded in 0ms:
src/nvidia/kernel/rmapi_node.rs:210:static mut LIVE_ENGINES: LiveEnginePool = LiveEnginePool::new();
src/nvidia/kernel/rmapi_node.rs:217:        (*ptr::addr_of!(LIVE_ENGINES))
src/nvidia/kernel/rmapi_node.rs:247:    let engines = &mut *ptr::addr_of_mut!(LIVE_ENGINES);
src/nvidia/kernel/rmapi_node.rs:272:    let engines = &*ptr::addr_of!(LIVE_ENGINES);
src/nvidia/kernel/rmapi_node.rs:289:    (*ptr::addr_of!(LIVE_ENGINES))
src/nvidia/kernel/rmapi_node.rs:315:    (&mut *ptr::addr_of_mut!(LIVE_ENGINES))
src/nvidia/kernel/rmapi_node.rs:331:    (&mut *ptr::addr_of_mut!(LIVE_ENGINES)).teardown_p2p_mailbox(gpu_a, gpu_b);
src/nvidia/kernel/rmapi_node.rs:441:        match (&mut *ptr::addr_of_mut!(LIVE_ENGINES)).by_gpu_mut(info.gpu) {
src/nvidia/kernel/rmapi_node.rs:462:    (&*ptr::addr_of!(LIVE_ENGINES))
src/nvidia/kernel/rmapi_node.rs:499:    if let Some(eng) = (&mut *ptr::addr_of_mut!(LIVE_ENGINES)).by_gpu_mut(info.gpu) {
src/nvidia/kernel/rmapi_node.rs:540:        if let Some(eng) = (&mut *ptr::addr_of_mut!(LIVE_ENGINES)).by_gpu_mut(info.gpu) {
src/nvidia/kernel/rmapi_node.rs:580:    (&mut *ptr::addr_of_mut!(LIVE_ENGINES)).activate(
src/nvidia/kernel/rmapi_node.rs:590:        let engines = &mut *ptr::addr_of_mut!(LIVE_ENGINES);
src/nvidia/kernel/rmapi_node.rs:636:        let (fault_ring_cpu, fault_ring_size) = (*ptr::addr_of!(LIVE_ENGINES))
src/nvidia/kernel/rmapi_node.rs:804:    (&mut *ptr::addr_of_mut!(LIVE_ENGINES)).activate_legacy(gpu_id, pci, profile, main_ctx_size);
src/nvidia/kernel/rmapi_node.rs:819:        (&mut *ptr::addr_of_mut!(LIVE_ENGINES)).deactivate_gpu(gpu_id);
src/nvidia/kernel/rmapi_node.rs:834:    (&mut *ptr::addr_of_mut!(LIVE_ENGINES)).flush_gpu_tlb(gpu_id, pdb_phys);
src/nvidia/kernel/rmapi_node.rs:839:    (&mut *ptr::addr_of_mut!(LIVE_ENGINES))
src/nvidia/kernel/rmapi_node.rs:859:    (&mut *ptr::addr_of_mut!(LIVE_ENGINES))
src/nvidia/kernel/rmapi_node.rs:885:    (&mut *ptr::addr_of_mut!(LIVE_ENGINES))
src/nvidia/kernel/rmapi_node.rs:910:    (&mut *ptr::addr_of_mut!(LIVE_ENGINES))
src/nvidia/kernel/rmapi_node.rs:933:    if let Some(eng) = (&mut *ptr::addr_of_mut!(LIVE_ENGINES)).by_gpu_mut(gpu_id) {
src/nvidia/kernel/rmapi_node.rs:948:    if let Some(eng) = (&mut *ptr::addr_of_mut!(LIVE_ENGINES)).by_gpu_mut(gpu_id) {
src/nvidia/kernel/rmapi_node.rs:963:    if let Some(eng) = (&mut *ptr::addr_of_mut!(LIVE_ENGINES)).by_gpu_mut(gpu_id) {
src/nvidia/kernel/rmapi_node.rs:979:    if let Some(eng) = (&mut *ptr::addr_of_mut!(LIVE_ENGINES)).by_gpu_mut(gpu_id) {
src/nvidia/kernel/rmapi_node.rs:996:    if let Some(eng) = (&mut *ptr::addr_of_mut!(LIVE_ENGINES)).by_gpu_mut(gpu_id) {
src/nvidia/kernel/rmapi_node.rs:1006:    (&*ptr::addr_of!(LIVE_ENGINES)).any_fault_buffer_enabled()
src/nvidia/kernel/rmapi_node.rs:1018:    (&mut *ptr::addr_of_mut!(LIVE_ENGINES)).service_all_replayable_faults(mapper)
src/nvidia/kernel/rmapi_node.rs:1075:        let Some(eng) = (&mut *ptr::addr_of_mut!(LIVE_ENGINES)).by_gpu_mut(gpu_id) else {
src/nvidia/kernel/rmapi_node.rs:1457:        &mut *ptr::addr_of_mut!(LIVE_ENGINES),
src/nvidia/kernel/rmapi_node.rs:1545:                (&mut *ptr::addr_of_mut!(LIVE_ENGINES)).service_all_interrupts();
src/nvidia/kernel/rmapi_node.rs:1547:                (&mut *ptr::addr_of_mut!(LIVE_ENGINES)).handle_pmu_mig_control(0, cmd, params_slice)
src/nvidia/kernel/rmapi_node.rs:1573:        &mut *ptr::addr_of_mut!(LIVE_ENGINES),
src/nvidia/kernel/rmapi_node.rs:1645:            (&mut *ptr::addr_of_mut!(LIVE_ENGINES)).clear_and_free();
src/nvidia/kernel/rmapi_node.rs:1653:        (&mut *node).close_full(&mut KernelOs, &mut *ptr::addr_of_mut!(LIVE_ENGINES), owner) as i32
src/nvidia/kernel/rmapi_engine.rs:2311:    pub fn deactivate(&mut self) {
1328:static long nv_rs_rmapi_ioctl(struct file *file, unsigned int command, unsigned long argument)
1491:    return nv_rs_rmapi_ioctl(file, command, (unsigned long)compat_ptr(arg));
1603:    .unlocked_ioctl = nv_rs_rmapi_ioctl,
1612:    .unlocked_ioctl = nv_rs_rmapi_ioctl,

exec
/bin/bash -c "cd /tmp/claude-1000/-mnt-6tb-nvdriver/1a833801-850e-4e84-ae13-d90ee6f3a96a/scratchpad/ext/ComfyUI-piFlow && nl -ba modules/loader_utils.py | sed -n '537,620p'" in /mnt/6tb
 succeeded in 0ms:
   537	            if m.bias is not None:
   538	                m.bias = torch.nn.Parameter(torch.empty_like(m.bias, dtype=dtype), requires_grad=False)
   539	    missing, unexpected = module.load_state_dict(sd, strict=False, assign=True)
   540	    if len(missing) > 0 or len(unexpected) > 0:
   541	        raise ValueError("Adapter tensors do not match the module: missing {}, unexpected {}".format(missing, unexpected))
   542	
   543	
   544	def patch_model_with_adapter(model, adapter_sd, key_mapping, adapter_strength=1.0):
   545	    """Clone a ComfyUI-native model and patch an adapter onto it.
   546	
   547	    The adapter's non-LoRA tensors replace base tensors as ComfyUI "set" weight patches; a ComfyUI-quantized
   548	    adapter weight is dequantized for its patch. Earlier weight patches on replaced tensors (e.g. from LoRA nodes)
   549	    are dropped. LoRA tensors go through ComfyUI's LoRA patching.
   550	    """
   551	    full_sd, lora_sd = split_adapter_state_dict(adapter_sd, model.model.model_config.unet_config["image_model"])
   552	    diffusion_model = model.model.diffusion_model
   553	
   554	    sd = {}
   555	    for key, value in full_sd.items():
   556	        if key in key_mapping:
   557	            convert_diffusers_to_comfyui(sd, value, key_mapping[key])
   558	        else:
   559	            layer, postfix = _quantization_layer_from_key(key)
   560	            if postfix is not None:
   561	                key = _mapped_weight_key(key_mapping, layer + ".weight")[:-len("weight")] + postfix
   562	            sd[key] = value
   563	
   564	    model_sd = diffusion_model.state_dict()
   565	
   566	    def in_model(key):
   567	        layer, postfix = _quantization_layer_from_key(key)
   568	        return (key if postfix is None else layer + ".weight") in model_sd
   569	
   570	    ignored = [k for k in sd if not in_model(k)]
   571	    if len(ignored) > 0:
   572	        logging.warning("Adapter tensors not in the model, ignored: {}".format(ignored))
   573	    sd = {k: v for k, v in sd.items() if in_model(k)}
   574	
   575	    for layer in {k[:-len(".comfy_quant")] for k in sd if k.endswith(".comfy_quant")}:
   576	        old = comfy.utils.get_attr(diffusion_model, layer)
   577	        linear = comfy.ops.mixed_precision_ops().Linear(old.in_features, old.out_features, bias=False, device="cpu")
   578	        load_adapter_module(linear, {k[len(layer) + 1:]: sd.pop(k) for k in list(sd) if k.rpartition(".")[0] == layer
   579	                                     and k.rpartition(".")[2] != "bias"})
   580	        sd[layer + ".weight"] = linear.weight.dequantize()
   581	    for key, value in sd.items():
   582	        # Packed formats (e.g. W4A8, W6A8) store a narrower tensor; compare against the logical weight shape.
   583	        expected = comfy.utils.get_attr(diffusion_model, key).shape
   584	        if value.shape != expected:
   585	            raise ValueError("Adapter tensor {} has shape {}, expected {}. Partial replacement is not supported.".format(
   586	                key, tuple(value.shape), tuple(expected)))
   587	
   588	    model = model.clone()
   589	    for key in sd:
   590	        model.patches.pop("diffusion_model." + key, None)
   591	    model.add_patches({"diffusion_model." + key: ("set", (value,)) for key, value in sd.items()}, 1.0)
   592	
   593	    if len(lora_sd) > 0:
   594	        model, _ = comfy.sd.load_lora_for_models(model, None, lora_sd, adapter_strength, 0)
   595	    return model

exec
/bin/bash -c "cd /mnt/6tb/daraskDSH && ls -l plugins/automation-gateway && ls -a plugins/deepseek-gen/engine && grep -rnEi 'block_cache|dense_first|engine.{0,18}turbo|edge_keep_percent' plugins/automation-gateway --exclude-dir=node_modules --exclude-dir=.git --exclude-dir=target --exclude-dir=build --binary-files=without-match | cut -c1-400 | head -85" in /mnt/6tb
 succeeded in 0ms:
total 32
-rw-rw---- 1 darask darask 13929 Dec  4 10:44 UI.md
-rw-rw-r-- 1 darask darask   341 Dec  3 18:55 caption_backend.json
-rw-rw-r-- 1 darask darask   482 Dec  3 16:38 plugin.yaml
drwxrwxr-x 3 darask darask  4096 Dec  5 17:57 src
drwxrwxr-x 2 darask darask  4096 Dec  3 17:14 workflows
.
..
.gitignore
Makefile
build
data
include
src
third_party
plugins/automation-gateway/src/main.py:292:                               "count", "unet", "mode", "dtype", "engine", "vbvr", "sparse", "block_cache") if job.get(k) not in (None, "")}
plugins/automation-gateway/src/main.py:537:DASH_HTML = '<!doctype html>\n<html lang="ja"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">\n<title>daraskDSH ダッシュボード</title>\n<style>\n:root{color-scheme:dark}\nbody{margin:0;font-family:system-ui,"Hiragino Sans",sans-serif;background:#14161a;color:#e8e9eb}\nheader{padding:10px 16px;background:#1d2026;dis

exec
/bin/bash -c "cd /mnt/6tb/daraskDSH && grep -rnEi 'video_generate|block_cache|sla_keep_percent|pi.{1,25}turbo|engine.{1,25}full|vbvr' plugins/automation-gateway --include='*.py' --include='*.go' --include='*.ts' --include='*.md' | head -130; cd /mnt/6tb/nvdriver && nl -ba src/nvidia/kernel/gpu.rs | sed -n '450,541p'; nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '2822,2847p;3362,3379p'" in /mnt/6tb
 succeeded in 0ms:
plugins/automation-gateway/src/main.py:34:H3_LORA_DEFAULT = "h3/external/H3_VBVR_Pro-V2.safetensors"
plugins/automation-gateway/src/main.py:292:                               "count", "unet", "mode", "dtype", "engine", "vbvr", "sparse", "block_cache") if job.get(k) not in (None, "")}
   450	        self.raw.as_ptr() == storage
   451	    }
   452	    /// Acquire adapter power before entering the RM thread and API phases.
   453	    /// # Safety
   454	    /// The caller holds the device-open gate. Removal joins that gate before
   455	    /// disabling PCI access. The lease pins the PCI owner through power put.
   456	    pub(crate) unsafe fn with_open_power<R>(&self, body: impl FnOnce() -> R) -> Result<R, i32> {
   457	        self.identity()?;
   458	        let _power = PowerReference::acquire((*self.raw.as_ptr()).pci)?;
   459	        self.identity()?;
   460	        Ok(body())
   461	    }
   462	    /// Immutable boot-derived architecture/implementation admitted at probe.
   463	    /// GV100 uses raw0x14, not RM control-architecture0x140. This does not prove
   464	    /// PF/VF runtime selection, actual HAL factory construction, or readiness.
   465	    pub fn identity(&self) -> Result<(u32, u32), i32> {
   466	        if self.removed() {
   467	            return Err(-19);
   468	        }
   469	        unsafe {
   470	            let gpu = self.raw.as_ptr();
   471	            Ok(((*gpu).architecture, (*gpu).implementation))
   472	        }
   473	    }
   474	    fn removed(&self) -> bool {
   475	        unsafe {
   476	            (&*ptr::addr_of!((*self.raw.as_ptr()).lifetime)).load(Ordering::Acquire)
   477	                & (REMOVED | CLOSED)
   478	                != 0
   479	        }
   480	    }
   481	    /// Acquire an owned process-context register backend. The GPU cleanup
   482	    /// owner retains its PCI lease until this cloned GPU/module lease drains.
   483	    /// This does not establish engine readiness or acquire a HAL operation lock.
   484	    ///
   485	    /// # Safety
   486	    /// Caller selects the actual physical HAL and holds its operation/access
   487	    /// policy lock for subsequent register sequences. Register writes must be
   488	    /// valid for actual GPU initialization/mapping/IRQ state; this guard grants
   489	    /// lifetime only. Removal must quiesce engines/IRQs before owner teardown.
   490	    /// Preserve an active module execution context through final guard Drop,
   491	    /// exactly as required for the underlying GpuLease.
   492	    pub unsafe fn register_io(&self) -> Result<GpuRegisters, i32> {
   493	        let gpu = self.try_clone()?;
   494	        Ok(GpuRegisters { gpu })
   495	    }
   496	    /// Acquire this owner's process-context sequence mutex and an owned GPU
   497	    /// lease. Removal blocks new acquisitions, then drains this mutex before
   498	    /// marking PCI removed. Recursive acquisition on the same task is forbidden.
   499	    ///
   500	    /// # Safety
   501	    /// Same actual HAL/access-policy and module-context requirements as
   502	    /// register_io. The mutex serializes this owner's operations only; it is
   503	    /// not the original RM global/multi-GPU lock hierarchy or a readiness token.
   504	    /// Must run in sleepable context, with no spinlock or RCU read-side section.
   505	    /// Drop must occur on the acquiring task. Registry/operation/PCI lock order
   506	    /// must be consistent; do not acquire a removal-held registry lock inside.
   507	    pub unsafe fn lock_register_io(&self) -> Result<LockedGpuRegisters, i32> {
   508	        let registers = self.register_io()?;
   509	        let cleanup = (*registers.gpu.raw.as_ptr()).cleanup.ok_or(-95)?;
   510	        let operation = cleanup.operation.ok_or(-95)?;
   511	        let status = (operation.lock)(cleanup.owner);
   512	        if status != 0 {
   513	            return Err(status);
   514	        }
   515	        // Acquisition may have slept while removal marked GPU removed.
   516	        if registers.gpu.removed() {
   517	            (operation.unlock)(cleanup.owner);
   518	            return Err(-19);
   519	        }
   520	        Ok(LockedGpuRegisters {
   521	            registers,
   522	            owner: cleanup.owner,
   523	            unlock: operation.unlock,
   524	        })
   525	    }
   526	}
   527	
   528	pub struct LockedGpuRegisters {
   529	    registers: GpuRegisters,
   530	    owner: *mut c_void,
   531	    unlock: unsafe extern "C" fn(*mut c_void),
   532	}
   533	struct PowerReference(NonNull<c_void>);
   534	impl PowerReference {
   535	    unsafe fn acquire(pci: NonNull<c_void>) -> Result<Self, i32> {
   536	        let status = nv_rs_pci_power_get(pci.as_ptr());
   537	        if status != 0 {
   538	            return Err(status);
   539	        }
   540	        Ok(Self(pci))
   541	    }
  2822	        return Err(-16); // -EBUSY (also checked, with the boot claim, by `boot_gsp_rm`)
  2823	    }
  2824	    // Every failure from here on may park the workspace and DMA context. Admit the boot
  2825	    // only if a parking slot is free, so a park never falls into the overflow path that
  2826	    // forgets its owner (Codex K3). The boot claim keeps it free until the boot returns.
  2827	    if !r595_park_slot_free() {
  2828	        return Err(-16);
  2829	    }
  2830	    // Level >= 9 keeps GSP-RM running as a live session: make sure a slot is free before
  2831	    // anything is booted (the boot claim keeps it free until install).
  2832	    if level >= 9 && R595_LIVE_SESSION_ENABLED {
  2833	        let pool = unsafe { &*ptr::addr_of!(GSP_SESSIONS) };
  2834	        if !pool.sessions.iter().any(|s| !s.active) {
  2835	            return Err(-12);
  2836	        }
  2837	    }
  2838	    let layout = SharedQueueLayout::silicon_default();
  2839	    *phase = R595Phase::Prepare;
  2840	    let mut ws = HeapWorkspace::allocate()?;
  2841	    let mut dma = unsafe { LinuxDma::from_owned_pci(pci, 32) }.map_err(|e| e.0)?;
  2842	    let prepared = prepare_boot_payload_dma(ws.as_mut(), &mut dma, loaded.bytes(), boot_id)
  2843	        .and_then(|()| prepare_r595_dma(ws.as_mut(), &mut dma, fw_family, &layout))
  2844	        .and_then(|()| prepare_r595_fsp_dma(ws.as_mut(), &mut dma, fw_family))
  2845	        .and_then(|()| prepare_r595_payloads(ws.as_mut(), &mut dma, pci));
  2846	    if let Err(e) = prepared {
  2847	        let _ = retire_r595(gpu_id, pci, ws, dma);
  3362	    }
  3363	    // Preserve software-only no-write gate when bringup=0.
  3364	    if level == 0 {
  3365	        return Err(-95);
  3366	    }
  3367	
  3368	    // A live session already owns this GPU's GSP, so a second open of the node must reuse
  3369	    // it. Booting again would hand GSP a second set of payload addresses, and
  3370	    // `GspSessionPool::install` would then tear down (reset included) the session it had
  3371	    // just created, publishing a session whose engine is stopped.
  3372	    if level >= 9 && has_session_for(unsafe { nv_rs_pci_gpu_id(pci) }) {
  3373	        return Ok(());
  3374	    }
  3375	
  3376	    // R595 with no bootstrap for this chip: refuse before requesting (and discarding) a
  3377	    // 70+ MB firmware image, so the result is always -EOPNOTSUPP, never -ENOENT.
  3378	    if gsp_abi() == GspAbiVersion::R595
  3379	        && !r595_bootstrap_available(fw_family)

exec
/bin/bash -c "cd /tmp/claude-1000/-mnt-6tb-nvdriver/1a833801-850e-4e84-ae13-d90ee6f3a96a/scratchpad/ext && grep -A45 -n 'def split_adapter_state_dict' ComfyUI-piFlow/modules/loader_utils.py; grep -nE 'parallel|delegate|subagent' /mnt/6tb/nvdriver/AGENTS.md; grep -n 'segments\\|signature' /mnt/6tb/daraskDSH/harness/runtime/ComfyUI/comfy/ldm/minimax*/**.py | head -60" in /mnt/6tb
 succeeded in 0ms:
84:def split_adapter_state_dict(adapter_sd, base_image_model):
85-    """Separate complete LoRA groups from tensors merged into the base model."""
86-    lora_roots = set()
87-    for key in adapter_sd:
88-        root = _key_without_suffix(key, _LORA_PRIMARY_SUFFIXES)
89-        if root is not None:
90-            lora_roots.add(root)
91-
92-    for root in lora_roots:
93-        matching_pairs = [
94-            pair for pair in _LORA_REQUIRED_PAIRS
95-            if root + pair[0] in adapter_sd or root + pair[1] in adapter_sd
96-        ]
97-        if not any(root + left in adapter_sd and root + right in adapter_sd
98-                   for left, right in matching_pairs):
99-            raise ValueError("Incomplete LoRA pair for adapter layer: {}".format(root))
100-
101-    lora_sd = {}
102-    full_sd = {}
103-
104-    for key, value in adapter_sd.items():
105-        root = _key_without_suffix(key, _LORA_COMPANION_SUFFIXES)
106-        if root not in lora_roots:
107-            full_sd[key] = value
108-            continue
109-
110-        lora_key = key
111-        if base_image_model in ("flux", "flux2") and not key.startswith(_LORA_NATIVE_PREFIXES):
112-            lora_key = "transformer." + key
113-        lora_sd[lora_key] = value
114-
115-    return full_sd, lora_sd
116-
117-
118-def _quantization_layer_from_key(key):
119-    for postfix in _QUANTIZATION_POSTFIXES:
120-        suffix = "." + postfix
121-        if key.endswith(suffix):
122-            return key[:-len(suffix)], postfix
123-    return None, None
124-
125-
126-def _mapped_weight_key(key_mapping, weight_key):
127-    mapped = key_mapping.get(weight_key)
128-    if mapped is None:
129-        return weight_key
3:These rules apply to every agent and subagent working in this directory. Put them in every subagent brief that could touch hardware, the original driver, or driver logic.
24:7. **Keep all 8 V100s productive via VFIO VMs & `--no-rebind`:** All 8 Tesla V100s on `geodd03` sit in isolated single-device IOMMU groups (`40, 41, 76, 77, 129, 130, 165, 166` with `intel_iommu=on iommu=pt`), allowing parallel disposable QEMU/KVM VFIO VMs (`tools/vm/run_vfio_guest.py --bdf <bdf>`) so a kernel bug or hang costs a ~10-second VM restart instead of a bare-metal host reboot. Never rebind a GPU back to stock `nvidia.ko` after `nvidia_rs.ko` or `vfio-pci` has touched it unless explicitly required and verified clean.
/mnt/6tb/daraskDSH/harness/runtime/ComfyUI/comfy/ldm/minimax/controlnet.py:71:    def step(self, index, c, t_emb, mod_segments, rope_freqs, transformer_options):
/mnt/6tb/daraskDSH/harness/runtime/ComfyUI/comfy/ldm/minimax/controlnet.py:73:        c = DiTBlock.forward(block, c, t_emb, mod_segments, rope_freqs, transformer_options=transformer_options)
/mnt/6tb/daraskDSH/harness/runtime/ComfyUI/comfy/ldm/minimax/model.py:259:def _mod_scale_shift(h, shift, scale, segments):
/mnt/6tb/daraskDSH/harness/runtime/ComfyUI/comfy/ldm/minimax/model.py:260:    # segments: [(start, stop, mod_row)] covering h contiguously.
/mnt/6tb/daraskDSH/harness/runtime/ComfyUI/comfy/ldm/minimax/model.py:261:    for a, b, row in segments:
/mnt/6tb/daraskDSH/harness/runtime/ComfyUI/comfy/ldm/minimax/model.py:266:def _mod_gate(x, gate, other, segments):
/mnt/6tb/daraskDSH/harness/runtime/ComfyUI/comfy/ldm/minimax/model.py:268:    for a, b, row in segments:
/mnt/6tb/daraskDSH/harness/runtime/ComfyUI/comfy/ldm/minimax/model.py:315:    def forward(self, x, t_emb, mod_segments, rope_freqs, transformer_options={}, attention=None):
/mnt/6tb/daraskDSH/harness/runtime/ComfyUI/comfy/ldm/minimax/model.py:318:        h = _mod_scale_shift(self.norm1(x), shift_msa, scale_msa, mod_segments)
/mnt/6tb/daraskDSH/harness/runtime/ComfyUI/comfy/ldm/minimax/model.py:319:        x = _mod_gate(x, gate_msa, attention(h, rope_freqs=rope_freqs, transformer_options=transformer_options), mod_segments)
/mnt/6tb/daraskDSH/harness/runtime/ComfyUI/comfy/ldm/minimax/model.py:320:        h = _mod_scale_shift(self.norm2(x), shift_mlp, scale_mlp, mod_segments)
/mnt/6tb/daraskDSH/harness/runtime/ComfyUI/comfy/ldm/minimax/model.py:321:        return _mod_gate(x, gate_mlp, self.mlp(h), mod_segments)
/mnt/6tb/daraskDSH/harness/runtime/ComfyUI/comfy/ldm/minimax/model.py:384:    """Static packed-sequence structure for one shape/conditioning signature."""
/mnt/6tb/daraskDSH/harness/runtime/ComfyUI/comfy/ldm/minimax/model.py:390:        segments = [("text", text_len)]  # (kind, n_rows)
/mnt/6tb/daraskDSH/harness/runtime/ComfyUI/comfy/ldm/minimax/model.py:414:                    segments.append(("cond", n))
/mnt/6tb/daraskDSH/harness/runtime/ComfyUI/comfy/ldm/minimax/model.py:422:                    segments.append(("cond_audio", rt * 2))
/mnt/6tb/daraskDSH/harness/runtime/ComfyUI/comfy/ldm/minimax/model.py:438:                    segments.append(("ref_img", n))
/mnt/6tb/daraskDSH/harness/runtime/ComfyUI/comfy/ldm/minimax/model.py:447:                        segments.append(("ref_audio", rt * 2))
/mnt/6tb/daraskDSH/harness/runtime/ComfyUI/comfy/ldm/minimax/model.py:460:                        segments.append(("ref_audio", rt * 2))
/mnt/6tb/daraskDSH/harness/runtime/ComfyUI/comfy/ldm/minimax/model.py:466:                    segments.append(("ref_img", n))
/mnt/6tb/daraskDSH/harness/runtime/ComfyUI/comfy/ldm/minimax/model.py:475:            segments.append(("audio", audio_t * 2))
/mnt/6tb/daraskDSH/harness/runtime/ComfyUI/comfy/ldm/minimax/model.py:482:        segments.append(("video", n_video))
/mnt/6tb/daraskDSH/harness/runtime/ComfyUI/comfy/ldm/minimax/model.py:494:        self.signature = (text_len, latent_t, latent_h, latent_w, audio_t)
/mnt/6tb/daraskDSH/harness/runtime/ComfyUI/comfy/ldm/minimax/model.py:501:        for kind, n in segments:
/mnt/6tb/daraskDSH/harness/runtime/ComfyUI/comfy/ldm/minimax/model.py:504:        self.segments = seg_abs
/mnt/6tb/daraskDSH/harness/runtime/ComfyUI/comfy/ldm/minimax/model.py:624:        # segments are contiguous: assemble by slices, embed rows follow segment order
/mnt/6tb/daraskDSH/harness/runtime/ComfyUI/comfy/ldm/minimax/model.py:627:        for a, b, kind in layout.segments:
/mnt/6tb/daraskDSH/harness/runtime/ComfyUI/comfy/ldm/minimax/model.py:649:    def _run_blocks(self, h, t_emb, mod_segments, layout, transformer_options):
/mnt/6tb/daraskDSH/harness/runtime/ComfyUI/comfy/ldm/minimax/model.py:662:                    return {"img": block(args["img"], args["t_emb"], args["mod_segments"], args["rope_freqs"],
/mnt/6tb/daraskDSH/harness/runtime/ComfyUI/comfy/ldm/minimax/model.py:665:                    {"img": h, "t_emb": t_emb, "mod_segments": mod_segments, "rope_freqs": rope_freqs,
/mnt/6tb/daraskDSH/harness/runtime/ComfyUI/comfy/ldm/minimax/model.py:669:                h = block(h, t_emb, mod_segments, rope_freqs, transformer_options=transformer_options)
/mnt/6tb/daraskDSH/harness/runtime/ComfyUI/comfy/ldm/minimax/model.py:731:        if layout is None or layout.signature != (text_len, latent_t, lat_h, lat_w, audio_t):
/mnt/6tb/daraskDSH/harness/runtime/ComfyUI/comfy/ldm/minimax/model.py:776:        unique_t = sorted({t_v, t_a} | {seg_t[k] for _, _, k in layout.segments}
/mnt/6tb/daraskDSH/harness/runtime/ComfyUI/comfy/ldm/minimax/model.py:789:        mod_segments = []
/mnt/6tb/daraskDSH/harness/runtime/ComfyUI/comfy/ldm/minimax/model.py:790:        for a, b, kind in layout.segments:
/mnt/6tb/daraskDSH/harness/runtime/ComfyUI/comfy/ldm/minimax/model.py:793:                mod_segments.extend(_tag_runs(a, b, row_base, text_tags))
/mnt/6tb/daraskDSH/harness/runtime/ComfyUI/comfy/ldm/minimax/model.py:795:                mod_segments.append((a, b, rows_to_mod_index(video_rows_t, SEG_TAG[kind])))
/mnt/6tb/daraskDSH/harness/runtime/ComfyUI/comfy/ldm/minimax/model.py:797:                mod_segments.append((a, b, rows_to_mod_index(audio_rows_t, SEG_TAG[kind])))
/mnt/6tb/daraskDSH/harness/runtime/ComfyUI/comfy/ldm/minimax/model.py:799:                mod_segments.append((a, b, row_base + SEG_TAG[kind]))
/mnt/6tb/daraskDSH/harness/runtime/ComfyUI/comfy/ldm/minimax/model.py:803:        h = self._run_blocks(h, t_emb, mod_segments, layout, transformer_options)
/mnt/6tb/daraskDSH/harness/runtime/ComfyUI/comfy/ldm/minimax/model.py:805:        # target streams are single contiguous segments (audio then video, last two)
/mnt/6tb/daraskDSH/harness/runtime/ComfyUI/comfy/ldm/minimax/model.py:806:        va, vb, _ = next(s for s in layout.segments if s[2] == "video")
/mnt/6tb/daraskDSH/harness/runtime/ComfyUI/comfy/ldm/minimax/model.py:807:        aa, ab, _ = next(s for s in layout.segments if s[2] == "audio")
/mnt/6tb/daraskDSH/harness/runtime/ComfyUI/comfy/ldm/minimax/model.py:866:        if layout is None or layout.signature != (text_len, latent_t, lat_h, lat_w, 0):
/mnt/6tb/daraskDSH/harness/runtime/ComfyUI/comfy/ldm/minimax/model.py:874:        unique_t = sorted({seg_t[k] for _, _, k in layout.segments})
/mnt/6tb/daraskDSH/harness/runtime/ComfyUI/comfy/ldm/minimax/model.py:878:        mod_segments = []
/mnt/6tb/daraskDSH/harness/runtime/ComfyUI/comfy/ldm/minimax/model.py:879:        for a, b, kind in layout.segments:
/mnt/6tb/daraskDSH/harness/runtime/ComfyUI/comfy/ldm/minimax/model.py:882:                mod_segments.extend(_tag_runs(a, b, row_base, text_tags))
/mnt/6tb/daraskDSH/harness/runtime/ComfyUI/comfy/ldm/minimax/model.py:884:                mod_segments.append((a, b, row_base + SEG_TAG[kind]))
/mnt/6tb/daraskDSH/harness/runtime/ComfyUI/comfy/ldm/minimax/model.py:888:        h = self._run_blocks(h, t_emb, mod_segments, layout, transformer_options)
/mnt/6tb/daraskDSH/harness/runtime/ComfyUI/comfy/ldm/minimax/model.py:890:        va, vb, _ = layout.segments[-1]  # the target image is the last segment

exec
/bin/bash -c "cd /mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src && nl -ba models/h3/kitchen.cu | sed -n '132,192p'; nl -ba sampling/sampling.cu | sed -n '16,53p;109,137p;177,200p'; grep -rnE 'job\\[\"engine\"\\]|setdefault\\(\"engine\"|get\\(\"engine\"|H3_LORA_DEFAULT' /mnt/6tb/daraskDSH/plugins/automation-gateway/src/main.py | cut -c1-500; nl -ba /mnt/6tb/daraskDSH/plugins/automation-gateway/src/main.py | sed -n '210,305p'" in /mnt/6tb
 succeeded in 0ms:
   132	__global__ void pool_keys_kernel(const float* ksums, int npad, int ntb, const float* lengths, float* k8t, float* ksc) {
   133	  const int h = blockIdx.x, d = threadIdx.x;  // 128 threads
   134	  const float* ks = ksums + (size_t)h * npad * kHD;
   135	  float* row = k8t + ((size_t)h * kHD + d) * ntb;  // this channel's values over the blocks
   136	  float sum = 0.f;
   137	  for (int n = 0; n < ntb; n++) sum += ks[(size_t)n * kHD + d] / lengths[n];
   138	  const float mean = sum / (float)ntb;
   139	  for (int n = 0; n < ntb; n++) row[n] = ks[(size_t)n * kHD + d] / lengths[n] - mean;
   140	  __shared__ float red[4];
   141	  for (int n = 0; n < ntb; n++) {
   142	    float v = fabsf(row[n]);
   143	    for (int o = 16; o; o >>= 1) v = fmaxf(v, __shfl_xor_sync(0xffffffffu, v, o));
   144	    if ((d & 31) == 0) red[d >> 5] = v;
   145	    __syncthreads();
   146	    float m = fmaxf(fmaxf(red[0], red[1]), fmaxf(red[2], red[3]));
   147	    float sc = fmaxf(m / 127.0f, 1e-12f);
   148	    float q = rintf(row[n] / sc);
   149	    row[n] = fminf(fmaxf(q, -127.f), 127.f);
   150	    if (d == 0) ksc[(size_t)h * ntb + n] = sc;
   151	    __syncthreads();
   152	  }
   153	}
   154	
   155	// Per (query block i, head h): s_j = (c8_i . k8_j) * (csc_i * log2s) * ksc_j with sink columns at -inf;
   156	// threshold = kth largest - |kth| * 1e-5. Sorting in shared memory (bitonic, descending).
   157	__global__ void topk_kernel(const int8_t* cen8, const float* cens, const float* k8, const float* ksc, int ntb, int P,
   158	                            int kk, float log2s, int s0, int s1, float* thr) {
   159	  extern __shared__ float sm[];
   160	  float* s = sm;             // [P]
   161	  float* c = sm + P;         // [128] the query centroid in channel order
   162	  const int i = blockIdx.x, h = blockIdx.y;
   163	  // cen8 is stored perm_d'd: channel d lives at perm(d)
   164	  for (int d = threadIdx.x; d < kHD; d += blockDim.x) {
   165	    int kc = d >> 5, rem = d & 31, hh = rem >> 4, r2 = rem & 15;
   166	    int p = kc * 32 + 8 * (r2 >> 2) + 4 * hh + (r2 & 3);
   167	    c[d] = (float)cen8[((size_t)h * ntb + i) * kHD + p];
   168	  }
   169	  __syncthreads();
   170	  const float rs = cens[(size_t)h * ntb + i] * log2s;
   171	  for (int j = threadIdx.x; j < P; j += blockDim.x) {
   172	    float v = -INFINITY;
   173	    if (j < ntb) {
   174	      const float* kj = k8 + (size_t)h * kHD * ntb + j;  // transposed [h, d, n]: neighbouring j read together
   175	      float acc = 0.f;
   176	      for (int d = 0; d < kHD; d++) acc += c[d] * kj[(size_t)d * ntb];  // integers: exact in any order
   177	      v = acc * rs * ksc[(size_t)h * ntb + j];
   178	      if (j >= s0 && j < s1) v = -INFINITY;
   179	    }
   180	    s[j] = v;
   181	  }
   182	  __syncthreads();
   183	  for (int size = 2; size <= P; size <<= 1)
   184	    for (int stride = size >> 1; stride > 0; stride >>= 1) {
   185	      for (int t = threadIdx.x; t < P; t += blockDim.x) {
   186	        int o = t ^ stride;
   187	        if (o > t) {
   188	          bool desc = (t & size) == 0;
   189	          float a = s[t], b = s[o];
   190	          if (desc ? (a < b) : (a > b)) s[t] = b, s[o] = a;
   191	        }
   192	      }
    16	    double b = std::sqrt(start) + (std::sqrt(end) - std::sqrt(start)) * i / (steps - 1);  // torch.linspace float64
    17	    ac *= 1.0 - b * b;
    18	    double s = std::sqrt((1 - ac) / ac);
    19	    sigmas[i] = (float)s;
    20	    log_sigmas[i] = std::log((float)s);  // sigmas.log().float() on float64 sigmas, then cast
    21	    log_sigmas[i] = (float)std::log(s);
    22	  }
    23	}
    24	
    25	void DiscreteSchedule::init_flow(float sh, float mult, int steps) {
    26	  flow = true, shift = sh, multiplier = mult;
    27	  sigmas.resize(steps), log_sigmas.resize(steps);
    28	  for (int i = 0; i < steps; i++) {
    29	    float t = ((float)(i + 1) / (float)steps) * mult;  // torch: (arange(1, n+1) / n) * multiplier, float32
    30	    sigmas[i] = sigma(t);
    31	    log_sigmas[i] = std::log(sigmas[i]);
    32	  }
    33	}
    34	
    35	float DiscreteSchedule::timestep(float sigma) const {
    36	  if (flow) return sigma * multiplier;
    37	  float ls = std::log(sigma);
    38	  int best = 0;
    39	  float bd = INFINITY;
    40	  for (size_t i = 0; i < log_sigmas.size(); i++) {
    41	    float d = std::fabs(ls - log_sigmas[i]);
    42	    if (d < bd) bd = d, best = (int)i;  // argmin keeps the first minimum
    43	  }
    44	  return (float)best;
    45	}
    46	
    47	float DiscreteSchedule::sigma(float t) const {
    48	  if (flow) {
    49	    float x = t / multiplier;
    50	    return shift == 1.f ? x : shift * x / (1.f + (shift - 1.f) * x);  // time_snr_shift
    51	  }
    52	  t = std::clamp(t, 0.f, (float)(sigmas.size() - 1));
    53	  int lo = (int)std::floor(t), hi = (int)std::ceil(t);
   109	}
   110	}  // namespace
   111	
   112	std::vector<float> calculate_sigmas(const DiscreteSchedule& ms, const std::string& sch, int steps) {
   113	  std::vector<float> s;
   114	  const float smin = ms.sigma_min(), smax = ms.sigma_max();
   115	  const int N = (int)ms.sigmas.size();
   116	  if (sch == "simple") {
   117	    double ss = (double)N / steps;
   118	    for (int x = 0; x < steps; x++) s.push_back(ms.sigmas[N - 1 - (int)(x * ss)]);
   119	    s.push_back(0);
   120	  } else if (sch == "normal" || sch == "sgm_uniform") {
   121	    float start = ms.timestep(smax), end = ms.timestep(smin);
   122	    bool append_zero = true;
   123	    std::vector<float> ts;
   124	    if (sch == "sgm_uniform") {
   125	      ts = linspace(start, end, steps + 1);
   126	      ts.pop_back();
   127	    } else {
   128	      int n = steps;
   129	      if (std::fabs(ms.sigma(end)) < 1e-5f) n++, append_zero = false;
   130	      ts = linspace(start, end, n);
   131	    }
   132	    for (float t : ts) s.push_back(ms.sigma(t));
   133	    if (append_zero) s.push_back(0);
   134	  } else if (sch == "karras") {
   135	    const float rho = 7.f;
   136	    auto ramp = linspace(0, 1, steps);
   137	    float mn = std::pow(smin, 1 / rho), mx = std::pow(smax, 1 / rho);
   177	      float a = (float)i / (float)(steps - 1 > 0 ? steps - 1 : 1);
   178	      s.push_back(std::tan(a * std::atan(smin) + (1 - a) * std::atan(smax)));
   179	    }
   180	    s.push_back(0);
   181	  } else {
   182	    fail("unknown scheduler " + sch);
   183	  }
   184	  return s;
   185	}
   186	
   187	std::vector<float> ksampler_sigmas(const DiscreteSchedule& ms, const std::string& sampler, const std::string& scheduler,
   188	                                   int steps, double denoise) {
   189	  bool discard = sampler == "dpm_2" || sampler == "dpm_2_ancestral" || sampler == "uni_pc" || sampler == "uni_pc_bh2";
   190	  auto calc = [&](int n) {
   191	    auto s = calculate_sigmas(ms, scheduler, n + (discard ? 1 : 0));
   192	    if (discard) s.erase(s.end() - 2);
   193	    return s;
   194	  };
   195	  if (denoise > 0.9999) return calc(steps);
   196	  if (denoise <= 0) return {};
   197	  auto s = calc((int)(steps / denoise));
   198	  return std::vector<float>(s.end() - (steps + 1), s.end());
   199	}
   200	
34:H3_LORA_DEFAULT = "h3/external/H3_VBVR_Pro-V2.safetensors"
75:    st["h3"] = not missing_h3 and (ROOT / "loras" / H3_LORA_DEFAULT).is_file()
283:        job["_status"], job["_missing"] = "backend_missing", st["h3_missing"] or [H3_LORA_DEFAULT]
   210	
   211	
   212	MAX_BODY = 64 << 20        # request body cap
   213	MAX_IMAGE = 32 << 20       # one decoded upload
   214	FRAME_ROOTS = ("outputs", "datasets")
   215	
   216	
   217	def body_len(headers):
   218	    n = int(headers.get("Content-Length") or 0)
   219	    if n < 0 or n > MAX_BODY:
   220	        raise ValueError("request body too large")
   221	    return n
   222	
   223	
   224	def admit(job, via):
   225	    """Turn a validated client job into a stored record: drop every private (_) field the client sent, assign the
   226	    id, and replace edit uploads by files under harness/runtime/uploads (the record keeps only their paths)."""
   227	    for k in [k for k in job if k.startswith("_")]:
   228	        del job[k]
   229	    job["id"] = f"{time.strftime('%Y%m%d-%H%M%S')}-{uuid.uuid4().hex[:8]}"
   230	    if job.get("kind") == "edit":
   231	        job["images"] = [save_upload(u, job["id"], i) for i, u in enumerate(job.get("images") or [])]
   232	    job["_status"] = "queued"
   233	    job["_created"] = time.strftime("%Y-%m-%dT%H:%M:%S%z")
   234	    job["_via"] = via
   235	    return job
   236	
   237	
   238	def artifact_path(job, i):
   239	    """The i-th artifact of a finished job, only if it lies in that job's output directory."""
   240	    arts = job.get("_artifacts") or []
   241	    if job.get("_status") != "completed" or i >= len(arts):
   242	        return None, None
   243	    base = (OUT_DIR / job["id"]).resolve()
   244	    p = Path(arts[i]["path"]).resolve()
   245	    if p.parent != base or not p.is_file():
   246	        return None, None
   247	    return p, arts[i]["content_type"]
   248	
   249	
   250	def frame_resolve(rel):
   251	    p, r = ui_resolve(rel)
   252	    if r.split("/")[0] not in FRAME_ROOTS:
   253	        raise ValueError("frame / reference images must be under outputs/ or datasets/")
   254	    return p, r
   255	
   256	
   257	def normalize_image(src, dest):
   258	    """Decode with PIL (WebP, EXIF orientation like ComfyUI LoadImage), write RGB PNG for the engine."""
   259	    from PIL import Image, ImageOps
   260	    with Image.open(src) as im:
   261	        im = ImageOps.exif_transpose(im).convert("RGB")
   262	        dest.parent.mkdir(parents=True, exist_ok=True)
   263	        im.save(dest, "PNG", compress_level=1)
   264	    return str(dest)
   265	
   266	
   267	def frame_data_uri(rel):
   268	    """Read a server-side image (UI-relative path under an allowed root) as a data URI."""
   269	    p, _rrel = ui_resolve(rel)
   270	    mime = {".png": "image/png", ".jpg": "image/jpeg", ".jpeg": "image/jpeg", ".webp": "image/webp"}.get(p.suffix.lower())
   271	    if not p.is_file() or mime is None:
   272	        raise ValueError(f"frame image must be an existing png/jpeg/webp under outputs/ or datasets/: {rel}")
   273	    return f"data:{mime};base64," + base64.b64encode(p.read_bytes()).decode()
   274	
   275	
   276	def run_job(job):
   277	    kind, model = job["kind"], job["model"]
   278	    st = backend_status()
   279	    if not st["engine"]:
   280	        job["_status"], job["_missing"] = "backend_missing", ["dsh-gen engine build"]
   281	        return
   282	    if kind == "video" and not st["h3"]:
   283	        job["_status"], job["_missing"] = "backend_missing", st["h3_missing"] or [H3_LORA_DEFAULT]
   284	        return
   285	    if model == "p-h3" and not st["p-h3"]:
   286	        job["_status"], job["_missing"] = "backend_missing", ["p-h3 weights"]
   287	        return
   288	    if model == "anima" and not st["anima"]:
   289	        job["_status"], job["_missing"] = "backend_missing", ["anima weights/TE/VAE"]
   290	        return
   291	    req = {k: job[k] for k in ("kind", "model", "prompt", "negative", "size", "seed", "steps", "cfg", "length",
   292	                               "count", "unet", "mode", "dtype", "engine", "vbvr", "sparse", "block_cache") if job.get(k) not in (None, "")}
   293	    req["id"] = job["id"]
   294	    req["out_dir"] = str(OUT_DIR / job["id"])
   295	    req["loras"] = [{"name": l["name"], "strength": float(l.get("strength", 1.0))} for l in job.get("loras") or []]
   296	    if kind == "edit":
   297	        req["images"] = list(job.get("images") or [])
   298	    if kind == "video":
   299	        d = UPLOADS / job["id"]
   300	        for key in ("first_frame", "last_frame"):
   301	            if job.get(key):
   302	                req[key] = normalize_image(frame_resolve(job[key])[0], d / f"{key}.png")
   303	        if job.get("ref_images"):
   304	            req["ref_images"] = [normalize_image(frame_resolve(r)[0], d / f"ref_{i}.png")
   305	                                 for i, r in enumerate(job["ref_images"])]

exec
/bin/bash -c "cd /mnt/6tb/nvdriver && grep -n 'R595_LIVE_SESSION_ENABLED\\|any_active_session()\\|has_session_for(\\|has_active_session(' src/nvidia/kernel/*.rs; nl -ba src/nvidia/kernel/rmapi_engine.rs | sed -n '2303,2358p'; nl -ba src/nvidia/src/rmapi/node.rs | sed -n '1823,1861p'; nl -ba kernel-open/nvidia/pci_driver.c | sed -n '148,166p;268,284p'" in /mnt/6tb
 succeeded in 0ms:
src/nvidia/kernel/gsp_bringup.rs:1823:pub fn has_active_session(gpu_id: u32) -> bool {
src/nvidia/kernel/gsp_bringup.rs:1830:pub fn has_session_for(gpu_id: u32) -> bool {
src/nvidia/kernel/gsp_bringup.rs:1835:pub fn any_active_session() -> bool {
src/nvidia/kernel/gsp_bringup.rs:1878:    if !has_active_session(gpu_id) {
src/nvidia/kernel/gsp_bringup.rs:2421:const R595_LIVE_SESSION_ENABLED: bool = false;
src/nvidia/kernel/gsp_bringup.rs:2832:    if level >= 9 && R595_LIVE_SESSION_ENABLED {
src/nvidia/kernel/gsp_bringup.rs:3133:        if level >= 9 && R595_LIVE_SESSION_ENABLED && post_init.is_ok() {
src/nvidia/kernel/gsp_bringup.rs:3294:        Ok(()) if level >= 9 && !R595_LIVE_SESSION_ENABLED => Err(-95),
src/nvidia/kernel/gsp_bringup.rs:3372:    if level >= 9 && has_session_for(unsafe { nv_rs_pci_gpu_id(pci) }) {
src/nvidia/kernel/rmapi_node.rs:1536:        if crate::gsp_bringup::any_active_session()
src/nvidia/kernel/rmapi_node.rs:1839:        if freed > 0 && crate::gsp_bringup::has_session_for(gpu_id) {
  2303	                self.pagepool_phys,
  2304	                GOLDEN_PAGEPOOL_SIZE,
  2305	            ),
  2306	            (GOLDEN_ATTRIB_CB_VA, self.attrib_cb_phys, attrib_bytes),
  2307	        ]
  2308	    }
  2309	
  2310	    #[inline(never)]
  2311	    pub fn deactivate(&mut self) {
  2312	        self.scrub_ce.active = false;
  2313	        self.restore_bar1_extended_pde1();
  2314	        self.disable_replayable_fault_buffer();
  2315	        self.disarm_pgraph_irq();
  2316	        if self.active && !self.pci.is_null() {
  2317	            // Exact `_nv028267rm` teardown order (0x20 -> 0x10 -> 0x08/0x04 -> 0x01):
  2318	            // 1. Disable all channels ever bound/enabled (`0x800004 + 8*ch |= 0x800`).
  2319	            for &ch in self.tracked_channels.as_slice() {
  2320	                let reg = CCSR_BASE + 4 + 8 * u64::from(ch);
  2321	                let cur = self.rd32(reg);
  2322	                self.wr32(reg, cur | 0x800);
  2323	            }
  2324	            // 2. Preempt all TSGs ever scheduled (`_nv040364rm` + `_nv028338rm`:
  2325	            //    write `0x2634 = 0x0100_0000 | tsg`, poll `0x2634 & (1 << 20) == 0`).
  2326	            for &entry in self.tracked_tsgs.as_slice() {
  2327	                if matches!(entry.runlist, 1..=5) {
  2328	                    continue;
  2329	                }
  2330	                self.wr32(TSG_PREEMPT_REG, 0x0100_0000 | (entry.tsg_id & 0xfff));
  2331	                for _ in 0..50_000 {
  2332	                    if self.rd32(TSG_PREEMPT_REG) & (1 << 20) == 0 {
  2333	                        break;
  2334	                    }
  2335	                    unsafe { nv_rs_os_busy_us(1) };
  2336	                }
  2337	            }
  2338	            // 3. Stop & drain all used runlists (`_nv028277rm` + `_nv028181rm` + `_nv028101rm`):
  2339	            //    disable scheduling (`0x2630`), submit empty runlists (`entries = 0`),
  2340	            //    runlist preempt (`0x2638 = mask`, poll `0x2638 & mask == 0`), re-enable `0x2630`.
  2341	            if self.used_runlists != 0 {
  2342	                let sched = self.rd32(SCHED_DISABLE_REG);
  2343	                self.wr32(SCHED_DISABLE_REG, sched | self.used_runlists);
  2344	                for rl in 0..MAX_RUNLISTS {
  2345	                    if (self.used_runlists >> rl) & 1 != 0 {
  2346	                        let idx = usize::from(self.runlist_flip[rl]);
  2347	                        let buf = self.runlist_bufs[rl][idx];
  2348	                        self.flush_bus();
  2349	                        self.wr32(RUNLIST_BASE_REG, (buf >> 12) as u32);
  2350	                        self.wr32(RUNLIST_SUBMIT_REG, (rl as u32) << 20);
  2351	                        self.runlist_flip[rl] ^= 1;
  2352	                    }
  2353	                }
  2354	                self.wr32(RUNLIST_PREEMPT_REG, self.used_runlists);
  2355	                for _ in 0..50_000 {
  2356	                    if self.rd32(RUNLIST_PREEMPT_REG) & self.used_runlists == 0 {
  2357	                        break;
  2358	                    }
  1823	    /// [`Self::detach_with`] with the hardware side of the channel classes.
  1824	    pub fn detach_full(
  1825	        &mut self,
  1826	        os: &mut dyn OsMemory,
  1827	        engine: &mut dyn Engine,
  1828	        gpu_id: u32,
  1829	    ) -> usize {
  1830	        let mut freed = 0;
  1831	        while let Some(device) = self.classes.device_on(gpu_id) {
  1832	            let mut bound = Bound {
  1833	                classes: &mut self.classes,
  1834	                gpus: &mut self.gpus,
  1835	                os: &mut *os,
  1836	                engine: &mut *engine,
  1837	                nested: &mut [],
  1838	            };
  1839	            if !self
  1840	                .server
  1841	                .free_object(device.client, device.handle, &mut bound)
  1842	            {
  1843	                break;
  1844	            }
  1845	            freed += 1;
  1846	        }
  1847	        freed
  1848	    }
  1849	}
   148	    if (decision < 0)
   149	        return -EIO;
   150	    if (decision == 0) {
   151	        if (action == NV_RS_PM_ACTION_STANDBY)
   152	            pci_save_state(pdev);
   153	        return 0;
   154	    }
   155	
   156	    /* Notify modeset first (nv.c:4527), then quiesce runtime engines/channels. */
   157	    nv_rs_modeset_notify_suspend(gpu_id);
   158	    if (nv_rs_gpu_pm_verify_alive(gpu) == 0)
   159	        nv_rs_gpu_owner_runtime_stop(owner);
   160	    else
   161	        dev_warn(dev, "GPU appears lost during PM suspend; skipping engine teardown\n");
   162	
   163	    pci_save_state(pdev);
   164	    pci_disable_device(pdev);
   165	    pci_set_power_state(pdev, PCI_D3hot);
   166	    return 0;
   268	        return 0;
   269	    decision = nv_rs_gpu_pm_runtime_suspend(nv_rs_gpu_owner_state(owner),
   270	                                            nv_rs_runtime_engines());
   271	    if (decision == -EAGAIN)
   272	        return -EAGAIN;
   273	    if (decision < 0)
   274	        return -EIO;
   275	    if (decision == 1) {
   276	        nv_rs_gpu_owner_runtime_stop(owner);
   277	        pci_save_state(pdev);
   278	        pci_disable_device(pdev);
   279	        pci_set_power_state(pdev, PCI_D3hot);
   280	    }
   281	    return 0;
   282	}
   283	
   284	static int nv_rs_pmops_runtime_resume(struct device *dev)

exec
/bin/bash -c "cd /mnt/6tb/nvdriver && nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '1354,1450p;1738,1816p;2288,2336p'; grep -nE 'fn .*event|nv_rs_rmapi_|fn .*fault' src/nvidia/kernel/gsp_bringup.rs | head -150" in /mnt/6tb
 succeeded in 0ms:
  1354	struct LiveGspSession {
  1355	    active: bool,
  1356	    gpu_id: u32,
  1357	    pci: *mut c_void,
  1358	    family: ArchFamily,
  1359	    engine: GspRpcEngine,
  1360	    workspace: *mut GspWorkspace,
  1361	    dma: Option<LinuxDma>,
  1362	    wpr_dma: Option<DmaBuffer>,
  1363	    cmdq_dma: Option<DmaBuffer>,
  1364	    msgq_dma: Option<DmaBuffer>,
  1365	    /// `kgspCreateRadix3` page tables; the `.fwimage` data pages are the chunks below.
  1366	    radix3_dma: Option<DmaBuffer>,
  1367	    /// `.fwimage` data pages, allocated as [`GSP_RADIX3_CHUNK_BYTES`] runs.
  1368	    radix3_data: [Option<DmaBuffer>; GSP_RADIX3_MAX_CHUNKS],
  1369	    /// `_kgspCreateSignatureMemdesc` buffer (`.fwsignature_<chip>`, 256-byte aligned).
  1370	    signature_dma: Option<DmaBuffer>,
  1371	    /// CrashCat sysmem queue handed to GSP-RM as `sysmemAddrOfCrashReportQueue`.
  1372	    crash_report_dma: Option<DmaBuffer>,
  1373	    bootloader_dma: Option<DmaBuffer>,
  1374	}
  1375	
  1376	impl LiveGspSession {
  1377	    const fn empty() -> Self {
  1378	        Self {
  1379	            active: false,
  1380	            gpu_id: 0,
  1381	            pci: ptr::null_mut(),
  1382	            family: ArchFamily::Turing,
  1383	            engine: GspRpcEngine::new(RingIndices::new(GSP_RING_PAGES), GSP_RPC_POLL_ITERS),
  1384	            workspace: ptr::null_mut(),
  1385	            dma: None,
  1386	            wpr_dma: None,
  1387	            cmdq_dma: None,
  1388	            msgq_dma: None,
  1389	            radix3_dma: None,
  1390	            radix3_data: [const { None }; GSP_RADIX3_MAX_CHUNKS],
  1391	            signature_dma: None,
  1392	            crash_report_dma: None,
  1393	            bootloader_dma: None,
  1394	        }
  1395	    }
  1396	
  1397	    /// R595 live session: `kgspUnloadRm` over `msgq` (no RPC once fatal), FSP clock-boost
  1398	    /// disable, then release on a valid halt or park otherwise (bus mastering cleared,
  1399	    /// recovery latched), exactly as the boot path decides.
  1400	    #[inline(never)]
  1401	    fn teardown_r595(&mut self) {
  1402	        // Withdraw the link before the DMA context it points into moves out of the slot
  1403	        // (Codex round 10, J2): from here only the local `dma` is used.
  1404	        let link = self.engine.r595;
  1405	        self.engine.r595 = R595Link::NONE;
  1406	        let ws = self.workspace;
  1407	        let Some(mut dma) = self.dma.take() else {
  1408	            return;
  1409	        };
  1410	        let mut host = GspPciHost {
  1411	            pci: self.pci,
  1412	            reg_save_area: [0; 8],
  1413	            queue: None,
  1414	        };
  1415	        let mut rpc = link.rpc;
  1416	        let unloaded = {
  1417	            let (q, elem, queue, pages) = unsafe {
  1418	                (
  1419	                    &mut (*ws).r595_q,
  1420	                    &mut (*ws).r595_elem,
  1421	                    (*ws).r595_queue.as_ref(),
  1422	                    &(*ws).r595_queue_pages,
  1423	                )
  1424	            };
  1425	            let mut mem = DmaQueueMem {
  1426	                dma: &mut dma,
  1427	                buf: queue,
  1428	                pages,
  1429	                len: (R595_QUEUE_PAGES as usize) * 0x1000,
  1430	            };
  1431	            nv_rs_core::gpu::gsp_boot_r595::unload_gsp_rm_r595(
  1432	                &mut host,
  1433	                q,
  1434	                &mut mem,
  1435	                elem,
  1436	                &mut rpc,
  1437	                nv_rs_core::gpu::gsp_boot_r595::R595UnloadPolls::SILICON,
  1438	            )
  1439	        };
  1440	        if link.clock_boost {
  1441	            let _ = nv_rs_core::gpu::gsp_boot_gb20x::gb20x_disable_clock_boost(
  1442	                &mut host,
  1443	                unsafe { &mut (*ws).r595_fsp_pkt },
  1444	                nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.fsp,
  1445	            );
  1446	        }
  1447	        if rpc.fatal {
  1448	            r595_latch_recovery(self.gpu_id);
  1449	        }
  1450	        let note_val = match unloaded.status {
  1738	static R595_RECOVERY_OVERFLOW: core::sync::atomic::AtomicBool =
  1739	    core::sync::atomic::AtomicBool::new(false);
  1740	/// One R595 boot at a time, claimed before the firmware request: serialises the latch
  1741	/// check, the boot and `R595_PARKED` across GPUs and entry paths.
  1742	static R595_BOOT_BUSY: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
  1743	
  1744	struct R595BootClaim;
  1745	
  1746	impl R595BootClaim {
  1747	    fn take() -> Option<Self> {
  1748	        use core::sync::atomic::Ordering;
  1749	        R595_BOOT_BUSY
  1750	            .compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed)
  1751	            .ok()
  1752	            .map(|_| Self)
  1753	    }
  1754	}
  1755	
  1756	impl Drop for R595BootClaim {
  1757	    fn drop(&mut self) {
  1758	        R595_BOOT_BUSY.store(false, core::sync::atomic::Ordering::Release);
  1759	    }
  1760	}
  1761	
  1762	/// Latches "reset required" for `gpu_id`.
  1763	fn r595_latch_recovery(gpu_id: u32) {
  1764	    use core::sync::atomic::Ordering;
  1765	    let key = gpu_id.wrapping_add(1);
  1766	    if R595_RECOVERY.iter().any(|s| s.load(Ordering::Acquire) == key) {
  1767	        return;
  1768	    }
  1769	    for s in R595_RECOVERY.iter() {
  1770	        if s.compare_exchange(0, key, Ordering::AcqRel, Ordering::Acquire).is_ok() {
  1771	            return;
  1772	        }
  1773	    }
  1774	    R595_RECOVERY_OVERFLOW.store(true, Ordering::Release);
  1775	}
  1776	
  1777	/// Whether `gpu_id` needs a reset before any new R595 boot.
  1778	fn r595_recovery_required(gpu_id: u32) -> bool {
  1779	    use core::sync::atomic::Ordering;
  1780	    let key = gpu_id.wrapping_add(1);
  1781	    R595_RECOVERY_OVERFLOW.load(Ordering::Acquire)
  1782	        || R595_RECOVERY.iter().any(|s| s.load(Ordering::Acquire) == key)
  1783	        || r595_cleanup_pending(gpu_id)
  1784	}
  1785	
  1786	/// Whether `gpu_id` still has parked R595 memory (either reason). Callers hold the R595
  1787	/// boot claim.
  1788	fn r595_cleanup_pending(gpu_id: u32) -> bool {
  1789	    unsafe { (*ptr::addr_of!(R595_PARKED)).iter().any(|p| p.active && p.gpu_id == gpu_id) }
  1790	}
  1791	
  1792	/// Whether `park_r595` has a free slot. Callers hold the R595 boot claim.
  1793	fn r595_park_slot_free() -> bool {
  1794	    unsafe { (*ptr::addr_of!(R595_PARKED)).iter().any(|p| !p.active) }
  1795	}
  1796	
  1797	/// Keeps `ws` and `dma` alive for `gpu_id`. With no free slot they are leaked on purpose
  1798	/// (still never freed under a possibly live device).
  1799	#[inline(never)]
  1800	fn park_r595(gpu_id: u32, ws: HeapWorkspace, dma: LinuxDma, reset_required: bool) {
  1801	    let parked = unsafe { &mut *ptr::addr_of_mut!(R595_PARKED) };
  1802	    let slot = parked.iter_mut().find(|p| !p.active);
  1803	    if reset_required || slot.is_none() {
  1804	        // With no slot left nothing else would block a new boot of this GPU.
  1805	        r595_latch_recovery(gpu_id);
  1806	    }
  1807	    match slot {
  1808	        Some(slot) => {
  1809	            slot.gpu_id = gpu_id;
  1810	            slot.active = true;
  1811	            slot.reset_required = reset_required;
  1812	            slot.workspace = ws.into_raw();
  1813	            slot.dma = Some(dma);
  1814	        }
  1815	        None => {
  1816	            let _ = ws.into_raw();
  2288	    }
  2289	    for slot in ws.radix3_data.iter_mut() {
  2290	        ok &= release_slot(slot, dma);
  2291	    }
  2292	    ok
  2293	}
  2294	
  2295	/// Frees an R595 boot's memory once nothing on the device can address it (COT never sent,
  2296	/// or GSP confirmed halted). Any buffer that fails to release, or a DMA context that fails
  2297	/// to close, keeps the whole workspace and context owned in the parking table (as "cleanup
  2298	/// pending", which blocks a new boot of this GPU) instead of dropping descriptors or
  2299	/// leaking an open context unowned. Returns whether everything was freed.
  2300	#[inline(never)]
  2301	fn retire_r595(gpu_id: u32, pci: *mut c_void, mut ws: HeapWorkspace, mut dma: LinuxDma) -> bool {
  2302	    if release_r595(ws.as_mut(), &mut dma) && dma.close_in_place().is_ok() {
  2303	        drop(ws);
  2304	        return true;
  2305	    }
  2306	    unsafe { nv_rs_bringup_note(pci, NOTE_GSP_UNLOAD, 0xdead_0003) };
  2307	    park_r595(gpu_id, ws, dma, false);
  2308	    false
  2309	}
  2310	
  2311	/// Allocates and fills the R595 boot memory (steps 1–2 of `gsp_boot_r595`): queue block,
  2312	/// LibOS init arguments, `RMARGS`, log buffers. Leaves the CPU queue state in
  2313	/// `ws.r595_q` and the bus addresses in `ws.r595_addrs`.
  2314	#[inline(never)]
  2315	fn prepare_r595_dma(
  2316	    ws: &mut GspWorkspace,
  2317	    dma: &mut LinuxDma,
  2318	    fw_family: GspFirmwareChipFamily,
  2319	    layout: &SharedQueueLayout,
  2320	) -> Result<(), i32> {
  2321	    let v = LibosVersion::for_family(fw_family).ok_or(-95)?;
  2322	    ws.r595_wpr = Some(DmaBuffer::allocate(dma, GSP_WPR_META_DMA_BYTES)?);
  2323	    if layout.total_bytes() != (R595_QUEUE_PAGES as u64) * 0x1000 {
  2324	        return Err(-22);
  2325	    }
  2326	    // Contiguous first; under DMA32 pressure fall back to single pages, as stock does.
  2327	    match DmaBuffer::allocate(dma, layout.total_bytes()) {
  2328	        Ok(b) => ws.r595_queue = Some(b),
  2329	        Err(_) => {
  2330	            for i in 0..R595_QUEUE_PAGES {
  2331	                ws.r595_queue_pages[i] = Some(DmaBuffer::allocate(dma, 0x1000)?);
  2332	            }
  2333	        }
  2334	    }
  2335	    ws.r595_libos = Some(DmaBuffer::allocate(dma, LIBOS_INIT_ARGS_BYTES as u64)?);
  2336	    ws.r595_rmargs = Some(DmaBuffer::allocate(
781:/// Live PCI BAR0 + sequencer host used by `GspRpcSession` under `nv_rs_rmapi_lock`.
1840:/// `gpu_id`, taking the forwarding lock (`nv_rs_rmapi_lock`) for it. Lock order: a caller may
1841:/// hold the RM API lock, never `nv_rs_rmapi_lock` (use [`teardown_gsp_rm_locked`] then).
1848:/// As [`teardown_gsp_rm`], for a caller that already holds `nv_rs_rmapi_lock` (RM API node
1854:/// The caller holds `nv_rs_rmapi_lock` (checked with lockdep / a warning in the kernel).
1857:    unsafe { nv_rs_rmapi_session_assert_held() };
1895:    // Lock order rm_api -> nv_rs_rmapi_lock, as everywhere else.
1903:/// The caller holds `nv_rs_rmapi_lock` (the shutdown close of the RM API node).
1906:    unsafe { nv_rs_rmapi_session_assert_held() };
1935:    // `&mut LinuxDma` per call, under `nv_rs_rmapi_lock`); the R580 page-ring queue is built
2468:    fn nv_rs_rmapi_session_lock();
2469:    fn nv_rs_rmapi_session_unlock();
2470:    fn nv_rs_rmapi_session_assert_held();
2473:/// Holds `nv_rs_rmapi_lock` (the lock RM ioctl forwarding reads the session pool under)
2480:        unsafe { nv_rs_rmapi_session_lock() };
2487:        unsafe { nv_rs_rmapi_session_unlock() };

exec
/bin/bash -c "cd /mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src && nl -ba models/h3/dit.cu | sed -n '292,389p'; nl -ba sampling/sampling.cu | sed -n '112,130p'; cd /mnt/6tb/daraskDSH/plugins/automation-gateway && nl -ba src/main.py | sed -n '24,80p;100,171p' | cut -c1-340" in /mnt/6tb
 succeeded in 0ms:
   292	  std::vector<std::pair<Tensor*, ccuda_dtype>> convert;  // raw uploads to convert after the copies
   293	  size_t bytes = 0;
   294	  explicit Loader(const STFile& f) : f(f), up(f) {}
   295	  void get(Tensor& dst, const std::string& k, int as = -1) {
   296	    const STTensor& t = f.get(k);
   297	    dst = up.tensor(t);
   298	    bytes += t.nbytes;
   299	    if (as >= 0 && (ccuda_dtype)as != t.dtype) convert.push_back({&dst, (ccuda_dtype)as});
   300	  }
   301	  void lin(Lin& l, const std::string& k, bool bias = false) {
   302	    l.key = k;
   303	    const STTensor& w = f.get(k + ".weight");
   304	    l.N = w.shape[0], l.K = w.shape[1];
   305	    if (w.dtype == CCUDA_I8) {
   306	      get(l.w, k + ".weight");
   307	      get(l.scale, k + ".weight_scale", CCUDA_F32);
   308	    } else {
   309	      get(l.w, k + ".weight", CCUDA_BF16);
   310	    }
   311	    if (bias || f.has(k + ".bias")) get(l.bias, k + ".bias", CCUDA_BF16);
   312	  }
   313	  void finish() {
   314	    up.run();
   315	    for (auto& c : convert) {
   316	      Tensor y = ops::to_dtype(*c.first, c.second);
   317	      y.shape = c.first->shape;
   318	      *c.first = y;
   319	    }
   320	    CK(cudaStreamSynchronize(st()));
   321	  }
   322	};
   323	}  // namespace
   324	
   325	bool Model::detect(const STFile& f) {
   326	  return f.has("blocks.0.adaln_proj.linear.weight") && f.has("token_refiner.final_norm.weight") &&
   327	         f.has("final_layer.video_out.weight");
   328	}
   329	
   330	std::shared_ptr<Model> Model::load(const STFile& f) {
   331	  auto m = std::make_shared<Model>();
   332	  m->path = f.path;
   333	  if (!f.has("adaln_t_table"))
   334	    fail("MiniMax H3: only the adaLN-curve checkpoints (adaln_t_table) are supported: " + f.path);
   335	  if (f.has("final_layer.video_out.weight") && f.get("final_layer.video_out.weight").shape[0] != 96)
   336	    fail("MiniMax H3: PDD head banks are not supported yet: " + f.path);
   337	  m->hidden = (int)f.get("blocks.0.norm1.weight").shape[0];
   338	  m->head_dim = (int)f.get("blocks.0.attn.q_norm.weight").shape[0];
   339	  m->heads = (int)(f.get("blocks.0.attn.qkv_proj.weight").shape[0] / 3 / m->head_dim);
   340	  m->ffn = (int)(f.get("blocks.0.mlp.fc1.weight").shape[0] / 2);
   341	  m->tdim = (int)f.get("adaln_t_table").shape[1];
   342	  m->text_dim = (int)f.get("condition_proj.weight").shape[1];
   343	  m->has_audio = f.has("final_layer.audio_out.weight");
   344	  int nblk = 0;
   345	  while (f.has("blocks." + std::to_string(nblk) + ".norm1.weight")) nblk++;
   346	  if (const char* e = getenv("H3_DEBUG_LAYERS")) nblk = std::min(nblk, atoi(e));  // tests: the first N blocks only
   347	  int nref = 0;
   348	  while (f.has("token_refiner.blocks." + std::to_string(nref) + ".norm1.weight")) nref++;
   349	  if (nblk > 64) fail("MiniMax H3: too many blocks");
   350	  Loader ld(f);
   351	  ld.get(m->t_table, "adaln_t_table", CCUDA_F32);
   352	  {
   353	    const STTensor& t = f.get("rope.inv_freq");
   354	    Tensor tmp = Tensor::from_host(t.data, t.shape, t.dtype);
   355	    m->inv_freq = ops::to_dtype(tmp, CCUDA_F32);
   356	    auto h = m->inv_freq.to_host();
   357	    m->inv_freq_h.assign((const float*)h.data(), (const float*)h.data() + m->inv_freq.numel());
   358	  }
   359	  ld.lin(m->cond_proj, "condition_proj", true);
   360	  ld.get(m->vproj_w, "video_patch_proj.weight", CCUDA_F32), ld.get(m->vproj_b, "video_patch_proj.bias", CCUDA_F32);
   361	  if (m->has_audio)
   362	    ld.get(m->aproj_w, "audio_patch_proj.weight", CCUDA_F32), ld.get(m->aproj_b, "audio_patch_proj.bias", CCUDA_F32);
   363	  auto block = [&](Block& b, const std::string& p, bool ada) {
   364	    ld.lin(b.qkv, p + ".attn.qkv_proj"), ld.lin(b.out, p + ".attn.out_proj");
   365	    ld.lin(b.fc1, p + ".mlp.fc1"), ld.lin(b.fc2, p + ".mlp.fc2");
   366	    ld.get(b.norm1, p + ".norm1.weight", CCUDA_BF16), ld.get(b.norm2, p + ".norm2.weight", CCUDA_BF16);
   367	    ld.get(b.q_norm, p + ".attn.q_norm.weight", CCUDA_BF16), ld.get(b.k_norm, p + ".attn.k_norm.weight", CCUDA_BF16);
   368	    if (ada) ld.get(b.ada_w, p + ".adaln_proj.linear.weight", CCUDA_F32), ld.get(b.ada_b, p + ".adaln_proj.linear.bias", CCUDA_F32);
   369	  };
   370	  m->refiner.resize(nref);
   371	  for (int i = 0; i < nref; i++) block(m->refiner[i], "token_refiner.blocks." + std::to_string(i), false);
   372	  ld.get(m->refiner_norm, "token_refiner.final_norm.weight", CCUDA_BF16);
   373	  m->blocks.resize(nblk);
   374	  for (int i = 0; i < nblk; i++) block(m->blocks[i], "blocks." + std::to_string(i), true);
   375	  ld.get(m->final_norm, "final_layer.norm.weight", CCUDA_BF16);
   376	  ld.get(m->final_ada_w, "final_layer.adaln_proj.linear.weight", CCUDA_F32);
   377	  ld.get(m->final_ada_b, "final_layer.adaln_proj.linear.bias", CCUDA_F32);
   378	  ld.get(m->vout_w, "final_layer.video_out.weight", CCUDA_F32), ld.get(m->vout_b, "final_layer.video_out.bias", CCUDA_F32);
   379	  if (m->has_audio)
   380	    ld.get(m->aout_w, "final_layer.audio_out.weight", CCUDA_F32), ld.get(m->aout_b, "final_layer.audio_out.bias", CCUDA_F32);
   381	  double t0 = now_s();
   382	  ld.finish();
   383	  m->bytes = ld.bytes;
   384	  fprintf(stderr, "h3: DiT %s: %d blocks, hidden %d, %s, %.1f GB in %.1f s\n", f.path.c_str(), nblk, m->hidden,
   385	          m->blocks[0].qkv.i8() ? "int8 convrot" : "bf16", ld.bytes / 1e9, now_s() - t0);
   386	  return m;
   387	}
   388	
   389	std::vector<Lin*> Model::lins() {
   112	std::vector<float> calculate_sigmas(const DiscreteSchedule& ms, const std::string& sch, int steps) {
   113	  std::vector<float> s;
   114	  const float smin = ms.sigma_min(), smax = ms.sigma_max();
   115	  const int N = (int)ms.sigmas.size();
   116	  if (sch == "simple") {
   117	    double ss = (double)N / steps;
   118	    for (int x = 0; x < steps; x++) s.push_back(ms.sigmas[N - 1 - (int)(x * ss)]);
   119	    s.push_back(0);
   120	  } else if (sch == "normal" || sch == "sgm_uniform") {
   121	    float start = ms.timestep(smax), end = ms.timestep(smin);
   122	    bool append_zero = true;
   123	    std::vector<float> ts;
   124	    if (sch == "sgm_uniform") {
   125	      ts = linspace(start, end, steps + 1);
   126	      ts.pop_back();
   127	    } else {
   128	      int n = steps;
   129	      if (std::fabs(ms.sigma(end)) < 1e-5f) n++, append_zero = false;
   130	      ts = linspace(start, end, n);
    24	ENV_FILE = Path(os.environ.get("DSH_ENV_FILE", str(Path.home() / ".config/darask-dsh/studio.env")))
    25	PORT = int(os.environ.get("DSH_GW_PORT", "8791"))
    26	
    27	SIGMAS = "1.0, 0.984753, 0.967905, 0.951688, 0.925372, 0.881923, 0.810083, 0.528718, 0.0"
    28	ANIMA_UNET = "anima-turbo-v1.2.safetensors"
    29	ANIMA_UNETS = ["anima-turbo-v1.2.safetensors", "anima-turbo-v1.2b.safetensors", "One obsession_animaV5turbo.safetensors"]
    30	H3_UNET = "10Eros_Max_h3_8stepTURBO_beta7.safetensors"
    31	H3_CLIP = "qwen3vl_32b_minimax_h3_int8_convrot.safetensors"
    32	H3_VAE_V = "minimax_h3_video_vae_fp16.safetensors"  # datasets-tree build used on this machine; bench_h3.py names a dully_seamless variant - pending comfy reply
    33	H3_VAE_A = "minimax_h3_audio_vae_fp32.safetensors"
    34	H3_LORA_DEFAULT = "h3/external/H3_VBVR_Pro-V2.safetensors"
    35	PI_H3_BASE = "minimax_h3_fl2va_pruned_int8_convrot.safetensors"
    36	PI_H3_ADAPTERS = ["h3/external/pi_h3_1_5_2step_adapter.safetensors", "h3/external/pi_h3_1_5_4step_adapter.safetensors"]
    37	
    38	_lock = threading.Lock()
    39	_queue = []
    40	_running = [None]
    41	
    42	
    43	def key_hash_expected():
    44	    try:
    45	        for line in ENV_FILE.read_text().splitlines():
    46	            if line.startswith("AUTOMATION_API_KEY_HASH="):
    47	                return line.split("=", 1)[1].strip().strip('"').strip("'")
    48	    except OSError:
    49	        pass
    50	    return None
    51	
    52	
    53	DSH_GEN = ROOT / "plugins/deepseek-gen/engine/build/dsh-gen"
    54	UPLOADS = ROOT / "harness/runtime/uploads"
    55	PH3_FILES = [("diffusion_models", "p-h3-image_int8_convrot.safetensors"),
    56	             ("text_encoders", "p-h3-image_text_encoder_int8_convrot.safetensors"),
    57	             ("vae", "p-h3-image_vae_int8_convrot.safetensors")]
    58	ANIMA_FILES = [("text_encoders", "qwen_3_06b_base.safetensors"), ("vae", "qwen_image_vae.safetensors")]
    59	H3_FILES = [("diffusion_models", H3_UNET), ("text_encoders", H3_CLIP), ("vae", H3_VAE_V), ("vae", H3_VAE_A)]
    60	
    61	
    62	def model_present(folder, name):
    63	    return (ROOT / "models" / folder / name).is_file()
    64	
    65	
    66	def backend_status():
    67	    st = {}
    68	    st["p-h3"] = all(model_present(f, n) for f, n in PH3_FILES)
    69	    st["anima"] = any(model_present("diffusion_models", u) for u in ANIMA_UNETS) and \
    70	        all(model_present(f, n) for f, n in ANIMA_FILES)
    71	    # pi-H3 (default engine): official FL2VA base + 2/4-step adapters; turbo: the 10Eros checkpoint
    72	    common = [(f, n) for f, n in H3_FILES if f != "diffusion_models"]
    73	    pi_ok = model_present("diffusion_models", PI_H3_BASE) and all((ROOT / "loras" / a).is_file() for a in PI_H3_ADAPTERS)
    74	    missing_h3 = [n for f, n in common if not model_present(f, n)] + ([] if pi_ok else [PI_H3_BASE + " + pi-H3 adapters"])
    75	    st["h3"] = not missing_h3 and (ROOT / "loras" / H3_LORA_DEFAULT).is_file()
    76	    st["h3_turbo"] = model_present("diffusion_models", H3_UNET)
    77	    st["h3_missing"] = missing_h3
    78	    st["engine"] = DSH_GEN.is_file()
    79	    return st
    80	
   100	            try:
   101	                self.p.kill()
   102	                self.p.wait(timeout=30)
   103	            except Exception:
   104	                pass
   105	        self.p = None
   106	
   107	    def _line(self, timeout):
   108	        import select
   109	        r, _, _ = select.select([self.p.stdout], [], [], timeout)
   110	        if not r:
   111	            self._kill()
   112	            raise RuntimeError(f"dsh-gen gave no reply within {timeout} s")
   113	        line = self.p.stdout.readline()
   114	        if not line:
   115	            self._kill()
   116	            raise RuntimeError("dsh-gen exited during the job (see harness/runtime/dsh-gen.log)")
   117	        return line
   118	
   119	    def run(self, req, timeout=3600):
   120	        if self.p is None or self.p.poll() is not None:
   121	            self._start()
   122	        try:
   123	            self.p.stdin.write(json.dumps(req, ensure_ascii=False) + "\n")
   124	            self.p.stdin.flush()
   125	        except OSError:
   126	            self._kill()
   127	            raise RuntimeError("dsh-gen is not accepting jobs")
   128	        line = self._line(timeout)
   129	        try:
   130	            res = json.loads(line)
   131	        except ValueError:
   132	            self._kill()
   133	            raise RuntimeError("dsh-gen protocol error: " + line.strip()[:200])
   134	        if res.get("id") != req["id"]:
   135	            self._kill()
   136	            raise RuntimeError("dsh-gen replied for another job")
   137	        return res
   138	
   139	
   140	_engine = DshGen()
   141	
   142	
   143	def save_upload(data_uri, jid, idx):
   144	    m = re.match(r"data:(image/(?:png|jpeg|webp));base64,(.*)", data_uri or "", re.S)
   145	    if not m:
   146	        raise ValueError("images must be png/jpeg/webp data URIs")
   147	    ext = {"image/png": "png", "image/jpeg": "jpg", "image/webp": "webp"}[m.group(1)]
   148	    d = UPLOADS / jid
   149	    d.mkdir(parents=True, exist_ok=True)
   150	    raw = base64.b64decode(m.group(2))
   151	    if len(raw) > MAX_IMAGE:
   152	        raise ValueError("image too large")
   153	    p = d / f"upload_{idx}.{ext}"
   154	    p.write_bytes(raw)
   155	    return normalize_image(p, d / f"image_{idx}.png")
   156	
   157	
   158	def parse_size(s, dw, dh):
   159	    if isinstance(s, str) and "x" in s:
   160	        try:
   161	            w, h = s.lower().split("x")
   162	            return int(w), int(h)
   163	        except ValueError:
   164	            pass
   165	    return dw, dh
   166	
   167	
   168	# ---------- job store ----------
   169	def job_path(jid):
   170	    return JOBS_DIR / f"{jid}.json"
   171	

exec
/bin/bash -c "cd /mnt/6tb/nvdriver && grep -rnE 'R595_LIVE_SESSION_ENABLED|owner.*last close|last close.*session' reports --include='*.md' | tail -20; cd ../daraskDSH && python3 - <<'PY'
import ast
m=ast.parse(open('plugins/automation-gateway/src/main.py').read());s=next(x.value.value for x in m.body if isinstance(x,ast.Assign) and getattr(x.targets[0],'id',None)=='DASH_HTML');import re
for k in ['block_cache','vbvr','h3Engine','h3Steps']:
 print(k,[s[max(0,i.start()-100):i.end()+130] for i in list(re.finditer(k,s))[:5]])
PY" in /mnt/6tb
 succeeded in 0ms:
reports/codex-review-r595-round19.md:2954:  2780	        if level >= 9 && R595_LIVE_SESSION_ENABLED && post_init.is_ok() {
reports/codex-review-r595-round19.md:3062:  2888	        Ok(()) if level >= 9 && !R595_LIVE_SESSION_ENABLED => Err(-95),
reports/codex-review-r595-round19.md:3684:  2780	        if level >= 9 && R595_LIVE_SESSION_ENABLED && post_init.is_ok() {
reports/codex-review-r595-round19.md:4746:  2888	        Ok(()) if level >= 9 && !R595_LIVE_SESSION_ENABLED => Err(-95),
reports/codex-review-r595-round19.md:7078:  2556	    if level >= 9 && R595_LIVE_SESSION_ENABLED {
reports/codex-review-r595-round19.md:7303:  2781	        if level >= 9 && R595_LIVE_SESSION_ENABLED && post_init.is_ok() {
reports/codex-review-r595-round19.md:7458:  2781	        if level >= 9 && R595_LIVE_SESSION_ENABLED && post_init.is_ok() {
reports/codex-review-r595-round19.md:13617:  2604	    if level >= 9 && R595_LIVE_SESSION_ENABLED {
reports/codex-review-r595-round19.md:13861:  2848	        if level >= 9 && R595_LIVE_SESSION_ENABLED && post_init.is_ok() {
reports/codex-review-r595-round19.md:13975:  2962	        Ok(()) if level >= 9 && !R595_LIVE_SESSION_ENABLED => Err(-95),
reports/codex-review-r595-round19.md:14330:  2604	    if level >= 9 && R595_LIVE_SESSION_ENABLED {
reports/codex-review-r595-round19.md:18368:  2984	        Ok(()) if level >= 9 && !R595_LIVE_SESSION_ENABLED => Err(-95),
reports/codex-review-r595-round19.md:18991:  2619	    if level >= 9 && R595_LIVE_SESSION_ENABLED {
reports/codex-review-r595-round19.md:20404:  2990	        Ok(()) if level >= 9 && !R595_LIVE_SESSION_ENABLED => Err(-95),
reports/codex-review-r595-round19.md:20546:  2619	    if level >= 9 && R595_LIVE_SESSION_ENABLED {
reports/codex-review-r595-round40.md:4307:  4288	  3179	        Ok(()) if level >= 9 && !R595_LIVE_SESSION_ENABLED => Err(-95),
reports/codex-review-r595-round40.md:5041:  5022	  3179	        Ok(()) if level >= 9 && !R595_LIVE_SESSION_ENABLED => Err(-95),
reports/codex-review-r595-round40.md:5466:  5447	  3023	        if level >= 9 && R595_LIVE_SESSION_ENABLED && post_init.is_ok() {
reports/codex-review-r595-round40.md:6409:  6390	  3023	        if level >= 9 && R595_LIVE_SESSION_ENABLED && post_init.is_ok() {
reports/codex-review-r595-round40.md:6704:  6685	  3179	        Ok(()) if level >= 9 && !R595_LIVE_SESSION_ENABLED => Err(-95),
block_cache []
vbvr []
h3Engine []
h3Steps []

exec
/bin/bash -c "cd /mnt/6tb/nvdriver && ls reports/*round4[678]* && grep -nE 'M5|freed > 0|runtime_started|parked worker' reports/*round47*.md | tail -25 | cut -c1-600; grep -n -A20 'pub fn release(&mut self, minor' src/nvidia/src/rmapi/*.rs" in /mnt/6tb
 succeeded in 0ms:
reports/codex-review-r595-round46.md
reports/codex-review-r595-round47.md
439:kernel-open/nvidia/gpu_owner.c:382:    if (owner->runtime_started) {
443:kernel-open/nvidia/gpu_owner.c:387:        owner->runtime_started = false;
1661:   324	    if (owner->runtime_started) {
1708:   371	        owner->runtime_started = true;
1719:   382	    if (owner->runtime_started) {
1724:   387	        owner->runtime_started = false;
1941:src/nvidia/kernel/rmapi_node.rs:1838:        if freed > 0 && crate::gsp_bringup::has_active_session(gpu_id) {
2134:  1838	        if freed > 0 && crate::gsp_bringup::has_active_session(gpu_id) {
3629:  1838	        if freed > 0 && crate::gsp_bringup::has_active_session(gpu_id) {
5919:| High | **J4 · Neither file close nor modeset close stops the worker.** With zero local devices freed, the session and its power reference survive last close. With `freed > 0`, release destroys the session directly and leaves the worker parked. The next open can return cached success with no session. | [rmapi_node.c:1144](/mnt/6tb/nvdriver/kernel-open/nvidia/rmapi_node.c:1144), [rmapi_node.c:1839](/mnt/6tb/nvdriver/kernel-open/nvidia/rmapi_node.c:1839), [rmapi_node.rs:1835](/mnt/6tb/nvdriver/src/nvidia/kernel/rmapi_node.rs:1835), [gpu_owner.c:324](/mnt/6tb/nvdriver/kernel-open/nvidia/gpu
5923:| High | **J4 · System suspend can leave a session published across D3hot.** A failed alive check skips stop and still powers down. Resume can then accept the worker’s cached success. On GV100 there is also an existing deadlock before stop: the alive check waits for the register lock held by the parked worker. | [pci_driver.c:158](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_driver.c:158), [pci_driver.c:202](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_driver.c:202), [adapter_start.rs:1913](/mnt/6tb/nvdriver/src/nvidia/kernel/adapter_start.rs:1913), [bar1_bringup.rs:664](/mnt/6tb/nvdriver/src/nvi
5935:| High | **J4 · Neither file close nor modeset close stops the worker.** With zero local devices freed, the session and its power reference survive last close. With `freed > 0`, release destroys the session directly and leaves the worker parked. The next open can return cached success with no session. | [rmapi_node.c:1144](/mnt/6tb/nvdriver/kernel-open/nvidia/rmapi_node.c:1144), [rmapi_node.c:1839](/mnt/6tb/nvdriver/kernel-open/nvidia/rmapi_node.c:1839), [rmapi_node.rs:1835](/mnt/6tb/nvdriver/src/nvidia/kernel/rmapi_node.rs:1835), [gpu_owner.c:324](/mnt/6tb/nvdriver/kernel-open/nvidia/gpu
5939:| High | **J4 · System suspend can leave a session published across D3hot.** A failed alive check skips stop and still powers down. Resume can then accept the worker’s cached success. On GV100 there is also an existing deadlock before stop: the alive check waits for the register lock held by the parked worker. | [pci_driver.c:158](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_driver.c:158), [pci_driver.c:202](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_driver.c:202), [adapter_start.rs:1913](/mnt/6tb/nvdriver/src/nvidia/kernel/adapter_start.rs:1913), [bar1_bringup.rs:664](/mnt/6tb/nvdriver/src/nvi
5974:| **High** | **Last close and PCI removal can miss teardown.** GPU release tests `freed > 0`, which counts local device objects. A genuine last close can free zero. PCI removal deletes the GPU from the RM table without withdrawing its GSP session. `LinuxDma` retains a PCI reference, but that does not keep the device powered, bound or usable after removal. [Release] · [Count semantics] · [Removal] · [Open-scoped power] | [GPU destruction calls unload] · [PM unload] | Track last attachment independently of the freed-object count. Join boot and forwarding and retire the exact session before 
6146:  1859	    // (the diagnostic node) leaves a session a parked worker owns alone; one it installed
6204:  1917	    // again below; nothing stores it between calls (Codex round 46, M5).
7061:src/nvidia/kernel/rmapi_node.rs:1838:        if freed > 0 && crate::gsp_bringup::has_active_session(gpu_id) {
7134:| High | **J4 · Neither file close nor modeset close stops the worker.** With zero local devices freed, the session and its power reference survive last close. With `freed > 0`, release destroys the session directly and leaves the worker parked. The next open can return cached success with no session. | [rmapi_node.c:1144](/mnt/6tb/nvdriver/kernel-open/nvidia/rmapi_node.c:1144), [rmapi_node.c:1839](/mnt/6tb/nvdriver/kernel-open/nvidia/rmapi_node.c:1839), [rmapi_node.rs:1835](/mnt/6tb/nvdriver/src/nvidia/kernel/rmapi_node.rs:1835), [gpu_owner.c:324](/mnt/6tb/nvdriver/kernel-open/nvidia/gpu
7138:| High | **J4 · System suspend can leave a session published across D3hot.** A failed alive check skips stop and still powers down. Resume can then accept the worker’s cached success. On GV100 there is also an existing deadlock before stop: the alive check waits for the register lock held by the parked worker. | [pci_driver.c:158](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_driver.c:158), [pci_driver.c:202](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_driver.c:202), [adapter_start.rs:1913](/mnt/6tb/nvdriver/src/nvidia/kernel/adapter_start.rs:1913), [bar1_bringup.rs:664](/mnt/6tb/nvdriver/src/nvi
7830:  1838	        if freed > 0 && crate::gsp_bringup::has_active_session(gpu_id) {
8602:   391	        owner->runtime_started = true;
9026:| High | **M5 remains open across teardown.** GV100 deactivation calls teardown without the forwarding mutex. If its GPU ID is zero and exactly one R595 session is active, lookup selects that session. Teardown can then move `session.dma` while an RPC holds `&mut *link.dma`. Boot also takes an unlocked shared reference to the pool during forwarding. | [GV100 caller](/mnt/6tb/nvdriver/src/nvidia/kernel/bar1_bringup.rs:757), [unguarded teardown](/mnt/6tb/nvdriver/src/nvidia/kernel/rmapi_node.rs:816), [lookup](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1836), [DMA move](/mnt/6tb/nvdri
9031:M5 OPEN / M9 CLOSED
9036:| High | **M5 remains open across teardown.** GV100 deactivation calls teardown without the forwarding mutex. If its GPU ID is zero and exactly one R595 session is active, lookup selects that session. Teardown can then move `session.dma` while an RPC holds `&mut *link.dma`. Boot also takes an unlocked shared reference to the pool during forwarding. | [GV100 caller](/mnt/6tb/nvdriver/src/nvidia/kernel/bar1_bringup.rs:757), [unguarded teardown](/mnt/6tb/nvdriver/src/nvidia/kernel/rmapi_node.rs:816), [lookup](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1836), [DMA move](/mnt/6tb/nvdri
9041:M5 OPEN / M9 CLOSED
src/nvidia/src/rmapi/system.rs:171:    pub fn release(&mut self, minor: u32) -> Option<u32> {
src/nvidia/src/rmapi/system.rs-172-        let gpu = self.by_minor(minor)?;
src/nvidia/src/rmapi/system.rs-173-        gpu.opens = gpu.opens.saturating_sub(1);
src/nvidia/src/rmapi/system.rs-174-        if gpu.opens != 0 {
src/nvidia/src/rmapi/system.rs-175-            return None;
src/nvidia/src/rmapi/system.rs-176-        }
src/nvidia/src/rmapi/system.rs-177-        gpu.attached = None;
src/nvidia/src/rmapi/system.rs-178-        Some(gpu.card.gpu_id)
src/nvidia/src/rmapi/system.rs-179-    }
src/nvidia/src/rmapi/system.rs-180-    /// GPU id of the attached GPU with this device instance.
src/nvidia/src/rmapi/system.rs-181-    pub fn attached_device(&self, instance: u32) -> Option<u32> {
src/nvidia/src/rmapi/system.rs-182-        self.gpus
src/nvidia/src/rmapi/system.rs-183-            .iter()
src/nvidia/src/rmapi/system.rs-184-            .flatten()
src/nvidia/src/rmapi/system.rs-185-            .filter_map(|gpu| gpu.attached)
src/nvidia/src/rmapi/system.rs-186-            .find(|attached| attached.device_instance == instance)
src/nvidia/src/rmapi/system.rs-187-            .map(|attached| attached.gpu_id)
src/nvidia/src/rmapi/system.rs-188-    }
src/nvidia/src/rmapi/system.rs-189-    /// GPU id of the attached GPU with this GPU instance.
src/nvidia/src/rmapi/system.rs-190-    pub fn attached_instance(&self, instance: u32) -> Option<u32> {
src/nvidia/src/rmapi/system.rs-191-        self.gpus

exec
/bin/bash -c "cd /mnt/6tb/daraskDSH && grep -rnEi 'engine.{1,42}turbo|.{0,30}block_cache_threshold|h3_turbo|Pi.H3.*default' harness --include='*.py' --include='*.go' --include='*.md' --exclude-dir=runtime --exclude-dir=.git | cut -c1-360 | head -90; grep -nE 'def validate|job.get\\(\"engine\"|h3_ok|h3_turbo|job.get\\(\"steps\"|setdefault\\(\"steps\"|job\\[\"steps\"\\]' plugins/automation-gateway/src/main.py | cut -c1-320" in /mnt/6tb
exec
/bin/bash -c "cd /mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src && nl -ba models/h3/dit.cu | sed -n '239,288p'; grep -rnE 'st\\.shape|shape.size\\(\\).*2|safetensors.*shape|nbytes =' core | head -65; grep -rn 'apply_loras(' . | head -85; cd /tmp/claude-1000/-mnt-6tb-nvdriver/1a833801-850e-4e84-ae13-d90ee6f3a96a/scratchpad/ext && grep -nE 'bf16|need|shape|alpha' ComfyUI-piFlow/tools/convert_minimax_h3_adapter_int8_convrot.py | head -40" in /mnt/6tb
 succeeded in 0ms:
76:    st["h3_turbo"] = model_present("diffusion_models", H3_UNET)
362:def validate(job):

 succeeded in 0ms:
   239	inline unsigned nblk_of(size_t n, int t = 256) { return (unsigned)((n + t - 1) / t); }
   240	
   241	// ---- linear layers ----
   242	// MXFP8 x [M, K] → out = x W^T (+ bias), the weight quantized once and cached on the Lin
   243	void lin_q8(const Lin& l, const bf16* x, int64_t M, bf16* out) {
   244	  if (!l.q8.defined()) l.q8 = fp8::quant_weight(l.w);
   245	  Tensor a8 = Tensor::empty({M, l.K}, CCUDA_U8);
   246	  Tensor as = Tensor::zeros({(int64_t)fp8::scale_bytes((int)M, (int)l.K)}, CCUDA_U8);
   247	  fp8::quant_rows<bf16>(x, a8.ptr<uint8_t>(), as.ptr<uint8_t>(), (int)M, (int)l.K);
   248	  gemm::linear_fp8((int)M, (int)l.N, (int)l.K, a8.data(), as.ptr<uint8_t>(), l.q8.q.data(), l.q8.s.ptr<uint8_t>(),
   249	                   l.bias.defined() ? l.bias.data() : nullptr, out, CCUDA_BF16, st());
   250	}
   251	void lin(const Lin& l, const bf16* x, int64_t M, bf16* out, bool fp8 = false) {
   252	  if (l.i8()) {
   253	    h3k::int8_linear(x, M, l.K, l.w.ptr<int8_t>(), l.scale.ptr<float>(), l.N,
   254	                     l.bias.defined() ? l.bias.ptr<bf16>() : nullptr, out, 0, st());
   255	  } else if (fp8) {
   256	    lin_q8(l, x, M, out);
   257	  } else {
   258	    gemm::linear((int)M, (int)l.N, (int)l.K, x, l.w.data(), CCUDA_BF16, nullptr, nullptr,
   259	                 l.bias.defined() ? l.bias.data() : nullptr, out, CCUDA_BF16, st());
   260	  }
   261	}
   262	// fc2(swiglu(gu)), gu [M, 2K]
   263	void lin_swiglu(const Lin& l, const bf16* gu, int64_t M, bf16* out, bool fp8 = false) {
   264	  if (l.i8()) {
   265	    h3k::int8_linear(gu, M, l.K, l.w.ptr<int8_t>(), l.scale.ptr<float>(), l.N, nullptr, out, 2, st());
   266	    return;
   267	  }
   268	  Tensor a = Tensor::empty({M, l.K}, CCUDA_BF16);
   269	  size_t n = (size_t)M * l.K;
   270	  swiglu_k<<<nblk_of(n), 256, 0, st()>>>(gu, a.ptr<bf16>(), (int)l.K, n);
   271	  if (fp8) {
   272	    lin_q8(l, a.ptr<bf16>(), M, out);
   273	    return;
   274	  }
   275	  gemm::linear((int)M, (int)l.N, (int)l.K, a.data(), l.w.data(), CCUDA_BF16, nullptr, nullptr, nullptr, out,
   276	               CCUDA_BF16, st());
   277	}
   278	void linear_f32(int64_t M, int64_t N, int64_t K, const float* x, const Tensor& w, const Tensor& b, float* out) {
   279	  gemm::linear((int)M, (int)N, (int)K, x, w.data(), CCUDA_F32, nullptr, nullptr, b.defined() ? b.data() : nullptr, out,
   280	               CCUDA_F32, st());
   281	}
   282	
   283	void rms_mod(const bf16* x, const Tensor& w, const bf16* mod, const int* modrow, int shift_c, int scale_c, int64_t rows,
   284	             int D, float eps, bf16* y) {
   285	  rms_mod_k<<<(unsigned)rows, 256, 0, st()>>>(x, w.ptr<bf16>(), mod, modrow, shift_c, scale_c, D, eps, y);
   286	}
   287	
   288	// ---- loading ----
core/safetensors.h:17:  size_t nbytes = 0;
core/safetensors.h:71:      t.nbytes = off[1].i64() - off[0].i64();
./models/h3/lora.cu:114:int apply_loras(Model& m, const std::vector<std::pair<std::string, float>>& want) {
./models/h3/dit.h:66:int apply_loras(Model& m, const std::vector<std::pair<std::string, float>>& want);
./dsh_gen.cu:528:    h3::apply_loras(*dit, lo);
./dsh_gen.cu:663:    h3::apply_loras(*dit, job.loras("p-h3"));
63:            out[layer + ".weight_scale"] = params.scale.float().reshape(-1, 1).contiguous()

exec
/bin/bash -c "nl -ba /mnt/6tb/daraskDSH/plugins/automation-gateway/src/main.py | sed -n '362,433p'" in /mnt/6tb
 succeeded in 0ms:
   362	def validate(job):
   363	    errs = []
   364	    model = job.get("model") or job.get("target")
   365	    kind = job.get("kind")
   366	    if model == "ph3":
   367	        model = "p-h3"
   368	    if model not in MODELS:
   369	        errs.append("model must be one of anima|h3|p-h3")
   370	    elif kind not in MODELS[model]:
   371	        errs.append(f"kind {kind} not supported for model {model}")
   372	    if kind != "train" and not job.get("prompt"):
   373	        errs.append("prompt is required")
   374	    if kind == "train":
   375	        if not job.get("folder"): errs.append("train requires folder (dataset dir)")
   376	        if not job.get("lora_name"): errs.append("train requires lora_name")
   377	    if kind == "video":
   378	        mode = job.get("mode") or "t2v"
   379	        if mode not in ("t2v", "i2v", "ref"):
   380	            errs.append("video mode must be one of t2v|i2v|ref")
   381	        else:
   382	            if mode == "i2v" and not job.get("first_frame") and not job.get("last_frame"):
   383	                errs.append("i2v requires first_frame (server path under outputs/ or datasets/)")
   384	            refs = job.get("ref_images") or []
   385	            if isinstance(refs, str):
   386	                refs = job["ref_images"] = [r.strip() for r in refs.split(",") if r.strip()]
   387	            if mode == "ref" and not refs:
   388	                errs.append("ref requires ref_images (1-9 server paths under outputs/ or datasets/)")
   389	            if len(refs) > 9:
   390	                errs.append("at most 9 ref_images")
   391	            checks = [(k, job.get(k)) for k in ("first_frame", "last_frame")] + [("ref_images", r) for r in refs]
   392	            for key, v in checks:
   393	                if v:
   394	                    try:
   395	                        fp, _r = frame_resolve(v)
   396	                        if not fp.is_file():
   397	                            errs.append(f"{key} not found: {v}")
   398	                        elif fp.suffix.lower() not in (".png", ".jpg", ".jpeg", ".webp"):
   399	                            errs.append(f"{key} must be png/jpeg/webp: {v}")
   400	                    except ValueError as e:
   401	                        errs.append(f"{key}: {e}")
   402	    if kind == "edit" and not job.get("images"):
   403	        errs.append("edit requires at least 1 image (data URI)")
   404	    if len(job.get("images") or []) > 8:
   405	        errs.append("at most 8 images")
   406	    if job.get("unet") and (model != "anima" or job["unet"] not in ANIMA_UNETS):
   407	        errs.append("unet is selectable only for anima (see anima_unets)")
   408	    for l in job.get("loras") or []:
   409	        name = l.get("name", "")
   410	        if "/pi_h3_" in name:
   411	            errs.append("pi-H3 adapters are applied by the engine (engine=pi, steps 2/4), not as LoRAs")
   412	        elif not name.startswith(f"{model}/"):
   413	            errs.append(f"lora {name!r} must live under loras/{model}/")
   414	        elif not (ROOT / "loras" / name).is_file():
   415	            errs.append(f"lora not found: {name}")
   416	    if not errs:
   417	        job["model"] = model
   418	    return errs
   419	
   420	
   421	
   422	# ---------- dashboard UI (/dash) : Access-side, no Bearer ----------
   423	# Externally this is only reachable through the Cloudflare tunnel, which is
   424	# protected by Cloudflare Access login (same as the comfy UI on :8789).
   425	# Locally the gateway listens on 127.0.0.1 only. The Bearer automation API
   426	# under /automation/v1 is a separate, independent auth domain.
   427	import mimetypes, struct
   428	
   429	UI_ROOTS = ["models", "loras", "datasets", "outputs"]
   430	IMG_EXT = {".png", ".jpg", ".jpeg", ".webp", ".gif", ".bmp"}
   431	VID_EXT = {".mp4", ".webm", ".mov"}
   432	AUD_EXT = {".mp3", ".wav", ".flac", ".ogg", ".m4a"}
   433	TXT_EXT = {".txt", ".md", ".json", ".yaml", ".yml", ".py", ".csv", ".log", ".toml", ".ini", ".js", ".mjs", ".sh"}

exec
/bin/bash -c "cd /mnt/6tb/nvdriver && nl -ba reports/codex-review-r595-round47.md | sed -n '9023,9033p'; cd /mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src && cat core/safetensors.h | sed -n '46,87p' && nl -ba models/h3/kitchen.cu | sed -n '80,112p'; nl -ba models/h3/upload.cu | head -122" in /mnt/6tb
 succeeded in 0ms:
  9023	codex
  9024	| Severity | Finding | Evidence (file:line) | Fix |
  9025	|---|---|---|---|
  9026	| High | **M5 remains open across teardown.** GV100 deactivation calls teardown without the forwarding mutex. If its GPU ID is zero and exactly one R595 session is active, lookup selects that session. Teardown can then move `session.dma` while an RPC holds `&mut *link.dma`. Boot also takes an unlocked shared reference to the pool during forwarding. | [GV100 caller](/mnt/6tb/nvdriver/src/nvidia/kernel/bar1_bringup.rs:757), [unguarded teardown](/mnt/6tb/nvdriver/src/nvidia/kernel/rmapi_node.rs:816), [lookup](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1836), [DMA move](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1407), [RPC borrow](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:948), [boot pool read](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2809) | Use exact GPU identity for teardown, including zero, and hold the forwarding mutex for every pool lookup and withdrawal. |
  9027	| Verified locally | Within one serialized forward, R595 skips the legacy DMA borrow. The RPC rejects a null link, its wait loop has no forwarding callback, and every normal exit after pointer assignment reaches the clear, including RPC errors and unmatched escapes. | [transport selection](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1918), [null check](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:943), [reply loop](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_boot_r595.rs:876), [common exit](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2090) | No call-local change required. |
  9028	| Verified in source | **M9 closed for publication reporting.** Install sets `active` before returning success. Only success emits stage 4. The no-slot branch parks and returns `false`, which propagates to open as `-EBUSY`. R595 live mode is gated off. | [gate](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2398), [park](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3292), [publication](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3310), [stage and errno](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3166), [open result](/mnt/6tb/nvdriver/kernel-open/nvidia/rmapi_node.c:1120) | None for M9. |
  9029	| Verified in source | **J5 preserves single-GPU R580 behavior.** Zero active sessions still yields `None`. One active session selects the same slot and uses the legacy queue. With multiple sessions the guard declines wildcard forwarding, but it also makes teardown of a real GPU ID zero silently skip its session. | [wildcard guard](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1581), [teardown lookup](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1836), [legacy queue](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1921) | Keep the sole-session lookup specific to forwarding. |
  9030	
  9031	M5 OPEN / M9 CLOSED
  9032	tokens used
  9033	55,180

  explicit STFile(const std::string& p) : path(p) {
    int fd = open(p.c_str(), O_RDONLY);
    if (fd < 0) fail("cannot open " + p);
    struct stat st;
    fstat(fd, &st);
    size = st.st_size;
    map = mmap(nullptr, size, PROT_READ, MAP_SHARED, fd, 0);
    close(fd);
    if (map == MAP_FAILED) fail("mmap failed " + p);
    uint64_t hlen;
    memcpy(&hlen, map, 8);
    if (hlen + 8 > size) fail("bad safetensors header " + p);
    JVal j = json_parse(std::string((const char*)map + 8, hlen));
    const uint8_t* base = (const uint8_t*)map + 8 + hlen;
    for (auto& kv : j.o) {
      if (kv.first == "__metadata__") {
        for (auto& m : kv.second.o) metadata[m.first] = m.second.s;
        continue;
      }
      STTensor t;
      t.dtype = st_dtype(kv.second["dtype"].s);
      for (auto& s : kv.second["shape"].a) t.shape.push_back(s.i64());
      auto& off = kv.second["data_offsets"].a;
      t.data = base + off[0].i64();
      t.nbytes = off[1].i64() - off[0].i64();
      tensors.emplace(kv.first, std::move(t));
    }
  }
  STFile(const STFile&) = delete;
  ~STFile() {
    if (map && map != MAP_FAILED) munmap(map, size);
  }
  bool has(const std::string& k) const { return tensors.count(k) > 0; }
  const STTensor& get(const std::string& k) const {
    auto it = tensors.find(k);
    if (it == tensors.end()) fail("tensor not found: " + k);
    return it->second;
  }
  // Number of blocks named prefix<i>. for i = 0, 1, 2, ...
  int count_blocks(const std::string& prefix) const {
    int n = 0;
    80	bool int8_linear_residual(const bf16* x, int64_t M, int64_t K, const int8_t* w, const float* w_scale, int64_t N,
    81	                          const bf16* bias, const bf16* rscale, const bf16* residual, bf16* out, int act,
    82	                          cudaStream_t st) {
    83	  PROF("int8_linear_res");
    84	  QuantX qx = quantize_x(x, M, K, 0, act, st);
    85	  bool ok = launch_cutlass_int8_dequant_residual(qx.q.data(), w, qx.s.data(), w_scale, bias, rscale, residual, out, M,
    86	                                                 N, K, kBF16, st);
    87	  CK(cudaGetLastError());
    88	  return ok;
    89	}
    90	
    91	void dequantize_int8_convrot(const int8_t* w, const float* w_scale, int64_t N, int64_t K, bf16* out, cudaStream_t st) {
    92	  launch_dequantize_int8_convrot_kernel(w, w_scale, out, N, K, N, 256, kBF16, st);
    93	  CK(cudaGetLastError());
    94	}
    95	
    96	void quantize_int8_convrot_weight(const bf16* w, int64_t N, int64_t K, int8_t* q, float* scale, cudaStream_t st) {
    97	  Tensor rot = Tensor::empty({N, K}, CCUDA_BF16, st);
    98	  launch_rotate_int8_convrot_weight_kernel(w, rot.data(), N, K, 256, kBF16, kBF16, st);
    99	  launch_quantize_int8_rowwise_kernel(rot.data(), q, scale, N, K, kBF16, false, 0, st);
   100	  CK(cudaGetLastError());
   101	}
   102	
   103	void rms_rope(bf16* q, bf16* k, int64_t S, int H, int64_t ld, const bf16* table, int rot_dim, const bf16* q_w,
   104	              const bf16* k_w, float eps, cudaStream_t st) {
   105	  PROF("rms_rope");
   106	  // q/k as [1, S, H, 128] views, freqs as [1, S, 1, rot/2, 2, 2] contiguous (ComfyUI's layout)
   107	  const int64_t half = rot_dim / 2, fs1 = half * 4;
   108	  launch_rms_rope_kernel(q, k, table, q_w, k_w, q, k, 1, S, H, kHD, rot_dim, 1, S, 1, S * ld, ld, kHD, 1, S * ld, ld,
   109	                         kHD, 1, S * ld, ld, kHD, 1, S * ld, ld, kHD, 1, S * fs1, fs1, fs1, 4, 2, 1, 1, 1, eps, kBF16,
   110	                         kBF16, kBF16, true, true, st);
   111	  CK(cudaGetLastError());
   112	}
     1	#include "upload.h"
     2	#include <fcntl.h>
     3	#include <sys/mman.h>
     4	#include <unistd.h>
     5	#include <algorithm>
     6	#include <atomic>
     7	#include <mutex>
     8	#include <thread>
     9	#include <cerrno>
    10	#include <exception>
    11	
    12	namespace h3 {
    13	namespace {
    14	// pinned staging buffers, kept for reuse (allocating pinned memory is slow)
    15	std::mutex g_pool_mu;
    16	std::vector<char*> g_pool;
    17	// every pooled buffer is kBuf bytes: one piece plus O_DIRECT alignment slack
    18	constexpr size_t kBuf = (16ull << 20) + 2 * 4096;
    19	char* get_buf(size_t n) {
    20	  {
    21	    std::lock_guard<std::mutex> l(g_pool_mu);
    22	    if (!g_pool.empty()) {
    23	      char* b = g_pool.back();
    24	      g_pool.pop_back();
    25	      return b;
    26	    }
    27	  }
    28	  char* b;
    29	  CK(cudaMallocHost(&b, n));
    30	  return b;
    31	}
    32	void put_buf(char* b) {
    33	  std::lock_guard<std::mutex> l(g_pool_mu);
    34	  g_pool.push_back(b);
    35	}
    36	}  // namespace
    37	
    38	void Uploader::add(const STTensor& t, void* dst, size_t src_off, size_t n) {
    39	  if (!n) n = t.nbytes - src_off;
    40	  size_t off = (size_t)(t.data - (const uint8_t*)f_.map) + src_off;
    41	  jobs_.push_back({off, n, dst});
    42	}
    43	Tensor Uploader::tensor(const STTensor& t) {
    44	  Tensor d = Tensor::empty(t.shape, t.dtype);
    45	  add(t, d.data());
    46	  return d;
    47	}
    48	size_t Uploader::queued() const {
    49	  size_t s = 0;
    50	  for (auto& j : jobs_) s += j.n;
    51	  return s;
    52	}
    53	
    54	namespace {
    55	// True when under half of the pages in [off, off + n) of f are in the page cache.
    56	bool mostly_uncached(const STFile& f, size_t off, size_t n) {
    57	  const size_t pg = 4096, a = off & ~(pg - 1), len = std::min(f.size, off + n) - a;
    58	  std::vector<unsigned char> v((len + pg - 1) / pg);
    59	  if (v.empty() || mincore((char*)f.map + a, len, v.data()) != 0) return false;
    60	  size_t res = 0;
    61	  for (unsigned char c : v) res += c & 1;
    62	  return res * 2 < v.size();
    63	}
    64	}  // namespace
    65	
    66	// Reads are file-contiguous runs of queued tensors (small neighbours are coalesced into one read, gaps
    67	// up to kGap are read and dropped), each at most kPiece bytes. A cold file is read with O_DIRECT: no
    68	// page-cache copy, ~12 GB/s on the 3-NVMe LV against ~7 GB/s buffered (2026-12-05). A file that is
    69	// mostly cached is read buffered. COMFY_LOAD_DIRECT=0/1 forces the mode.
    70	size_t Uploader::run(int threads) {
    71	  if (jobs_.empty()) return 0;
    72	  // the destinations come from the stream-ordered pool: copies wait for the compute stream's work so far
    73	  cudaEvent_t ready;
    74	  CK(cudaEventCreateWithFlags(&ready, cudaEventDisableTiming));
    75	  CK(cudaEventRecord(ready, compute_stream()));
    76	  std::sort(jobs_.begin(), jobs_.end(), [](const Job& a, const Job& b) { return a.off < b.off; });
    77	  constexpr size_t kPiece = 16ull << 20, kGap = 64ull << 10, kAlign = 4096;
    78	  struct Seg {
    79	    size_t at, n;  // offset inside the read, bytes
    80	    char* dst;
    81	  };
    82	  struct Read {
    83	    size_t off, n;
    84	    std::vector<Seg> segs;
    85	  };
    86	  std::vector<Read> reads;
    87	  size_t total = 0;
    88	  for (auto& j : jobs_) {
    89	    total += j.n;
    90	    for (size_t o = 0; o < j.n; o += kPiece) {
    91	      const size_t off = j.off + o, n = std::min(kPiece, j.n - o);
    92	      char* dst = (char*)j.dst + o;
    93	      if (!reads.empty()) {
    94	        Read& r = reads.back();
    95	        const size_t end = r.off + r.n;
    96	        if (off >= end && off - end <= kGap && off + n - r.off <= kPiece) {
    97	          r.segs.push_back({off - r.off, n, dst});
    98	          r.n = off + n - r.off;
    99	          continue;
   100	        }
   101	      }
   102	      reads.push_back({off, n, {{0, n, dst}}});
   103	    }
   104	  }
   105	  bool direct = mostly_uncached(f_, reads.front().off, reads.back().off + reads.back().n - reads.front().off);
   106	  if (const char* e = getenv("COMFY_LOAD_DIRECT")) direct = atoi(e) != 0;
   107	  int fd = open(f_.path.c_str(), O_RDONLY | (direct ? O_DIRECT : 0));
   108	  if (fd < 0 && direct) fd = open(f_.path.c_str(), O_RDONLY), direct = false;
   109	  int bfd = -1;  // shared buffered descriptor, opened on the first read-time O_DIRECT refusal
   110	  std::mutex bfd_mu;
   111	  auto buffered_fd = [&] {
   112	    std::lock_guard<std::mutex> l(bfd_mu);
   113	    if (bfd < 0) bfd = open(f_.path.c_str(), O_RDONLY);
   114	    return bfd;
   115	  };
   116	  if (fd < 0) fail("cannot open " + f_.path);
   117	  std::atomic<size_t> next{0};
   118	  std::atomic<bool> failed{false};
   119	  threads = std::max(1, std::min<int>(threads, (int)reads.size()));
   120	  std::exception_ptr first_error;
   121	  std::mutex err_mu;
   122	  auto worker = [&] {

exec
/bin/bash -c "python3 - <<'PY'
import json, pathlib,struct
root=pathlib.Path('/mnt/6tb/daraskDSH')
files=list((root/'loras/h3/external').glob('pi*.safetensors'))+list((root/'models/diffusion_models').glob('minimax_h3_fl2va*'))
for p in files:
 with open(p,'rb') as f: j=json.loads(f.read(int.from_bytes(f.read(8),'little')))
 print(p.name, [(k,j[k]['shape'],j[k]['dtype']) for k in ['blocks.0.attn.out_proj.weight_scale','transformer_blocks.0.adaln_proj.linear.weight','blocks.0.adaln_proj.linear.weight','norm_out.norm.weight','norm_out.linear.weight','blocks.0.norm1.weight'] if k in j]);
PY" in /mnt/6tb
 succeeded in 0ms:
pi_h3_1_5_4step_adapter.safetensors [('transformer_blocks.0.adaln_proj.linear.weight', [96768, 8], 'F16'), ('norm_out.norm.weight', [5376], 'F16'), ('norm_out.linear.weight', [10752, 8], 'F16')]
pi_h3_1_5_2step_adapter.safetensors [('transformer_blocks.0.adaln_proj.linear.weight', [96768, 8], 'F16'), ('norm_out.norm.weight', [5376], 'F16'), ('norm_out.linear.weight', [10752, 8], 'F16')]
minimax_h3_fl2va_pruned_int8_convrot.safetensors [('blocks.0.attn.out_proj.weight_scale', [5376, 1], 'F32'), ('blocks.0.adaln_proj.linear.weight', [96768, 8], 'F16'), ('blocks.0.norm1.weight', [5376], 'BF16')]

exec
/bin/bash -c "cd /mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src && nl -ba dsh_gen.cu | sed -n '159,176p;682,731p'; grep -n 'req\\[\\|setdefault\\|engine.*pi' /mnt/6tb/daraskDSH/plugins/automation-gateway/src/main.py | cut -c1-240 | head -65; cd /mnt/6tb/nvdriver && nl -ba src/nvidia/kernel/rmapi_node.rs | sed -n '1531,1551p' && nl -ba kernel-open/nvidia/rmapi_node.c | sed -n '1421,1450p'" in /mnt/6tb
 succeeded in 0ms:
   159	  CK(cudaStreamSynchronize(st()));
   160	  fprintf(stderr, "dsh-gen: loaded %s in %.2f s\n", key.c_str(), now_s() - t0);
   161	  g_res[key] = {o, now_s()};
   162	  return o;
   163	}
   164	void drop(const std::string& key) {
   165	  g_res.erase(key);
   166	  g_pin.erase(key);
   167	  trim_pool();
   168	}
   169	
   170	std::map<std::string, h3::TextCond> g_h3_text;    // te + prompt + pictures hash
   171	std::map<std::string, ph3::TextCond> g_ph3_text;  // te + prompt (text only)
   172	
   173	// ------------------------------------------------------------------ small helpers
   174	__global__ void chw_to_hwc_k(const float* x, float* y, int C, size_t P) {
   175	  size_t i = (size_t)blockIdx.x * blockDim.x + threadIdx.x;
   176	  if (i < P * C) y[(i % P) * C + i / P] = x[i];
   682	  double t3 = now_s();
   683	  h3::sample(*dit, tc, nullptr, video, audio, 1, lh, lw, 2, o);
   684	  CK(cudaStreamSynchronize(st()));
   685	  const double t_sample = now_s() - t3;
   686	
   687	  double t4 = now_s();
   688	  Tensor z = Tensor::empty({lh, lw, 24}, CCUDA_F32);
   689	  chw_to_hwc_k<<<nb((size_t)lh * lw * 24), 256, 0, st()>>>(video.ptr<float>(), z.ptr<float>(), 24, (size_t)lh * lw);
   690	  Tensor img = vae->decode(z);
   691	  img.shape = {1, lh * 16, lw * 16, 3};
   692	  auto files = media::save_png(img, out_prefix(job, "img"));
   693	  JVal r = jobj({{"pictures_s", jnum(t_pics)}, {"te_s", jnum(t_te)}, {"lora_s", jnum(t_lora)}, {"sample_s", jnum(t_sample)},
   694	                 {"decode_s", jnum(now_s() - t4)}});
   695	  JVal outs = jarr({});
   696	  for (auto& f : files) outs.a.push_back(jstr(f));
   697	  return jobj({{"outputs", outs}, {"timing", r}});
   698	}
   699	
   700	// ------------------------------------------------------------------ dispatch
   701	JVal run_job(const JVal& j) {
   702	  Job job{j};
   703	  const std::string model = job.str("model", job.str("target")), kind = job.str("kind");
   704	  double t0 = now_s();
   705	  JVal r;
   706	  g_pin.clear();
   707	  if (model == "anima" && kind == "image") r = run_anima(job);
   708	  else if (model == "h3" && kind == "video") r = run_h3(job);
   709	  else if ((model == "p-h3" || model == "ph3") && kind == "image") r = run_ph3(job, false);
   710	  else if ((model == "p-h3" || model == "ph3") && kind == "edit") r = run_ph3(job, true);
   711	  else fail("unsupported job: model " + model + ", kind " + kind);
   712	  g_pin.clear();
   713	  r.o.push_back({"id", jstr(job.str("id"))});
   714	  r.o.push_back({"ok", jbool(true)});
   715	  r.o.push_back({"total_s", jnum(now_s() - t0)});
   716	  return r;
   717	}
   718	
   719	JVal error_result(const JVal* j, const std::string& msg) {
   720	  std::string id = j && j->get("id") && (*j)["id"].t == JVal::STR ? (*j)["id"].s : "";
   721	  return jobj({{"id", jstr(id)}, {"ok", jbool(false)}, {"error", jstr(msg)}});
   722	}
   723	
   724	void setup_paths(int argc, char** argv) {
   725	  Paths& p = paths();
   726	  char exe[4096];
   727	  ssize_t n = readlink("/proc/self/exe", exe, sizeof exe - 1);
   728	  exe[n > 0 ? n : 0] = 0;
   729	  // the binary lives in <engine>/build/: data/ is in <engine>/
   730	  p.base = fs::path(exe).parent_path().parent_path().string();
   731	  std::string root = getenv("DSH_ROOT") ? getenv("DSH_ROOT") : "/mnt/6tb/daraskDSH";
134:        if res.get("id") != req["id"]:
293:    req["id"] = job["id"]
294:    req["out_dir"] = str(OUT_DIR / job["id"])
295:    req["loras"] = [{"name": l["name"], "strength": float(l.get("strength", 1.0))} for l in job.get("loras") or []]
297:        req["images"] = list(job.get("images") or [])
302:                req[key] = normalize_image(frame_resolve(job[key])[0], d / f"{key}.png")
304:            req["ref_images"] = [normalize_image(frame_resolve(r)[0], d / f"ref_{i}.png")
411:            errs.append("pi-H3 adapters are applied by the engine (engine=pi, steps 2/4), not as LoRAs")
537:DASH_HTML = '<!doctype html>\n<html lang="ja"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">\n<title>daraskDSH ダッシュボード</title>\n<style>\n:root{color-scheme:dark}\nbody{margin:0;font-famil
  1531	    }
  1532	    #[cfg(not(nv_rs_edu_guest))]
  1533	    {
  1534	        let params_slice = block(params, params_length);
  1535	        // Turing–Blackwell live GSP-RM RPC forwarding (`ALLOC`/`CONTROL`/`FREE`/`DUP_OBJECT`/`MAP_MEMORY_DMA`).
  1536	        if crate::gsp_bringup::any_active_session()
  1537	            && matches!(escape, 0x29 | 0x2a | 0x2b | 0x34 | 0x57)
  1538	            && crate::gsp_bringup::forward_escape(0, escape, top, params_slice).is_some()
  1539	        {
  1540	            return 0;
  1541	        }
  1542	        if escape == 0x2a && top.len() >= 32 {
  1543	            let cmd = u32::from_le_bytes([top[8], top[9], top[10], top[11]]);
  1544	            if cmd == 0x2080_1702 {
  1545	                (&mut *ptr::addr_of_mut!(LIVE_ENGINES)).service_all_interrupts();
  1546	            } else if let Some(st) =
  1547	                (&mut *ptr::addr_of_mut!(LIVE_ENGINES)).handle_pmu_mig_control(0, cmd, params_slice)
  1548	            {
  1549	                let b = st.0.to_le_bytes();
  1550	                top[28] = b[0];
  1551	                top[29] = b[1];
  1421	                nested_len = 0;
  1422	                goto copy_top;
  1423	            }
  1424	        }
  1425	    }
  1426	    if (mutex_lock_interruptible(&nv_rs_rmapi_lock)) {
  1427	        result = -ERESTARTSYS;
  1428	        goto out;
  1429	    }
  1430	    /* The lock was dropped for the user copy: a GPU may have left meanwhile. */
  1431	    if (!admin && nv_rs_unpriv_profiling()) {
  1432	        if (request.command == 0x2a && request.size >= 12) {
  1433	            u32 ctrl_cmd = *(u32 *)(top + 8);
  1434	            u32 cls = ctrl_cmd >> 16;
  1435	            u32 cat = ctrl_cmd >> 8;
  1436	            if (cat == 0x208020u || cat == 0x208030u ||
  1437	                cls == 0xb0ccu || cls == 0xb1ccu || cls == 0xb2ccu)
  1438	                admin = true;
  1439	        } else if (request.command == 0x2b && request.size >= 16) {
  1440	            u32 hclass = *(u32 *)(top + 12);
  1441	            if (hclass == 0xb0ccu || hclass == 0xb1ccu || hclass == 0xb2ccu)
  1442	                admin = true;
  1443	        }
  1444	    }
  1445	    gpu_access = nv_rs_rmapi_gpu_access(&access);
  1446	    result = nv_rs_rmapi_execute(nv_rs_rmapi_state, owner, admin, control_node,
  1447	                                 gpu_access, request.command, top, request.size, params, length,
  1448	                                 nested, nested_len, writes, &write_count);
  1449	    mutex_unlock(&nv_rs_rmapi_lock);
  1450	    if (nv_rs_runtime_engines() && result != 0)

exec
/bin/bash -c "cd /mnt/6tb/daraskDSH && python3 - <<'PY'
import struct,json,pathlib,re,collections
root=pathlib.Path('.')
def header(p):
 with open(p,'rb') as f:return json.loads(f.read(int.from_bytes(f.read(8),'little')))
b=header(next((root/'models/diffusion_models').glob('minimax_h3_fl2va*')))
for p in sorted((root/'loras/h3/external').glob('pi*.safetensors')):
 j=header(p);mapping={'norm_out.norm':'final_layer.norm','norm_out.linear':'final_layer.adaln_proj.linear','proj_out':'final_layer.video_out','audio_proj_out':'final_layer.audio_out'}; full=pair=0;errors=[]
 for k,v in j.items():
  if k=='__metadata__' or '.lora_B.' in k:continue
  if k.startswith('transformer_blocks.'):
   _,idx,t=k.split('.',2);base='blocks.'+idx+'.';
   if '.lora_A.' in k:
    tr=t.split('.lora_A.')[0];q=base+{'attn.to_out.0':'attn.out_proj','ff.net.0.proj':'mlp.fc1','ff.net.2':'mlp.fc2'}[tr]+'.weight';r,I=v['shape'];O,r2=j[k.replace('lora_A','lora_B')]['shape'];pair+=1
    if r"'!=r2 or [O,I]!=b[q]['"'shape']:errors.append(k)
    continue
   q=base+t
  else:
   n,e=k.rsplit('.',1);q=mapping[n]+'.'+e
  full+=1
  if v['shape']"'!=b[q]['"'shape']:errors.append(k)
 print(p.name,pair,full,errors)
f=lambda x:struct.unpack('f',struct.pack('f',x))[0]
for n in (2,4):
 last=f(.5/(n-1+.5));ts=[f(1+f(f(f(last-1)*i)/(n-1))) for i in range(n)];native=[f(f(12*t)/f(1+f(11*t))) for t in ts]+[0];ref=[f(12*t/(1+11*t)) for t in [f(1+i*(.5/(n-1+.5)-1)/(n-1)) for i in range(n)]]+[0]; print(n,native,ref)
PY" in /mnt/6tb
 succeeded in 0ms:
pi_h3_1_5_2step_adapter.safetensors 150 57 []
pi_h3_1_5_4step_adapter.safetensors 150 57 []
2 [1.0, 0.8571429252624512, 0] [1.0, 0.8571428656578064, 0]
4 [1.0, 0.967741847038269, 0.8999999761581421, 0.6666666269302368, 0] [1.0, 0.9677419662475586, 0.8999999761581421, 0.6666666865348816, 0]

exec
/bin/bash -c "cd /mnt/6tb/nvdriver && grep -rnE 'nv_rs_gpu_first_open\\(|run_runtime_hold\\(|fn deactivate\\(|fn disarm_pgraph_irq\\(' src/nvidia/kernel kernel-open --include='*.rs' --include='*.c' | head -80; nl -ba kernel-open/nvidia/diagnostic.c | sed -n '237,251p'" in /mnt/6tb
 succeeded in 0ms:
src/nvidia/kernel/rmapi_engine.rs:732:    pub fn disarm_pgraph_irq(&mut self) {
src/nvidia/kernel/rmapi_engine.rs:2311:    pub fn deactivate(&mut self) {
src/nvidia/kernel/pmu_bringup.rs:2817:                                crate::bar1_bringup::run_runtime_hold(
src/nvidia/kernel/bar1_bringup.rs:663:pub(crate) fn run_runtime_hold(
src/nvidia/kernel/adapter_start.rs:1711:pub unsafe extern "C" fn nv_rs_gpu_first_open(key: *const gpu_registry::Key) -> i32 {
kernel-open/nvidia/gpu_owner.c:180:    err = nv_rs_gpu_first_open(&owner->key);
kernel-open/nvidia/gpu_owner.c:588:    return nv_rs_gpu_first_open(&owner->key);
   237	    nv_rs_event_workqueue_destroy();
   238	fail_queue:
   239	    nv_rs_file_cleanup_queue_destroy(&nv_rs_file_cleanup_queue);
   240	    kfree(nv_rs_device_state);
   241	    return status;
   242	}
   243	static void __exit nvidia_rs_exit(void)
   244	{
   245	    misc_deregister(&nv_rs_control);
   246	    nv_rs_pci_driver_unregister();
   247	    nv_rs_uvm_node_exit();
   248	    nv_rs_rmapi_node_exit();
   249	    nv_rs_event_workqueue_destroy();
   250	    /* No retained delayed item can coexist with module exit: each owns a pin.
   251	     * Join a last worker that has put its pin but has not returned yet. */

exec
/bin/bash -c "cd /mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src && grep -n 'st()' kernels/ops.h && nl -ba sampling/sampling.cu | sed -n '115,125p'; cd /mnt/6tb/daraskDSH && python3 - <<'PY'
import ast,re
m=ast.parse(open('plugins/automation-gateway/src/main.py').read());s=next(x.value.value for x in m.body if isinstance(x,ast.Assign) and getattr(x.targets[0],'id',None)=='DASH_HTML');
for line in s.splitlines():
 if 'engine' in line and ('turbo' in line or 'pi' in line) or ('steps' in line and ('value' in line or 'video' in line)):
  print(line[:750])
PY" in /mnt/6tb
 succeeded in 0ms:
7:cudaStream_t st();
10:void convert(const void* x, ccuda_dtype xt, void* y, ccuda_dtype yt, size_t n, cudaStream_t s = st());
   115	  const int N = (int)ms.sigmas.size();
   116	  if (sch == "simple") {
   117	    double ss = (double)N / steps;
   118	    for (int x = 0; x < steps; x++) s.push_back(ms.sigmas[N - 1 - (int)(x * ss)]);
   119	    s.push_back(0);
   120	  } else if (sch == "normal" || sch == "sgm_uniform") {
   121	    float start = ms.timestep(smax), end = ms.timestep(smin);
   122	    bool append_zero = true;
   123	    std::vector<float> ts;
   124	    if (sch == "sgm_uniform") {
   125	      ts = linspace(start, end, steps + 1);
<div class="row"><div><label>ステップ (0=既定)</label><input id="tsteps" type="number" value="0"></div>
$("go").onclick=async()=>{if($("kind").value==="train"){const job={kind:"train",model:$("model").value,folder:"/mnt/6tb/daraskDSH/"+$("tds").value,trigger:$("ttrig").value,purpose:$("tpurpose").value,lora_name:$("tname").value,steps:parseInt($("tsteps").value||"0"),rank:parseInt($("trank").value||"0"),seed:parseInt($("seed").value||"42")};
 if($("steps").value)job.steps=parseInt($("steps").value); if($("length").value)job.length=parseInt($("length").value);
 if(job.kind==="video"){const e=$("h3eng").value;job.engine=e==="turbo"?"turbo":e==="full"?"full":"pi";if(e==="pi2"||e==="pi4")job.steps=e==="pi4"?4:2;else delete job.steps;job.mode=$("vmode").value;if(job.mode==="ref"){job.ref_images=$("vref").value.split(",").map(x=>x.trim()).filter(x=>x);if(!job.ref_images.length){$("gomsg").textContent="ref には参照画像を指定してください";return}}if(job.mode==="i2v"){if($("vfirst").value)job.first_frame=$("vfirst").value;if($("vlast").value)job.last_frame=$("vlast").value;if(!job.first_frame&&!job.last_frame){$("gomsg").textContent="I2V には開始画像を指定してください（左のファイル閲覧から指定できます）";return}}}
(async()=>{CAT=await(await fetch("/dash/api/catalog")).json();$("bstat").textContent="backends: "+Object.keys(CAT.backends).filter(k=>CAT.backends[k]===true).join(", ");buildRoots();buildModels();list("outputs");jobs();setInterval(jobs,4000);const cb=await(await fetch("/dash/api/caption/backend")).json();$("capbackend").textContent="engine: "+cb.engine+" / "+cb.model+" / "+(cb.configured?"接続済み":"プラグイン接続待ち（ジョブは awaiting_backend で記録されます）")})();

exec
/bin/bash -c "cd /mnt/6tb/daraskDSH && grep -rn 'n_free - 1\\|n_free-1' harness/runtime/ComfyUI/comfy plugins/deepseek-gen/engine/src/models/h3 --include='*.py' --include='*.cu' | head -25; cd /mnt/6tb/nvdriver && nl -ba src/nvidia/kernel/rmapi_engine.rs | sed -n '709,760p;2358,2435p' && grep -n 'nv_rs_gpu_owner_first_open\\|nv_rs_gpu_first_open' kernel-open/nvidia/*.c" in /mnt/6tb
 succeeded in 0ms:
plugins/deepseek-gen/engine/src/models/h3/kitchen.cu:282:  const int kk = std::max(0, std::min(n_free - 1, std::max(1, (int)std::nearbyint((double)keep * n_free))));
   709	                } else {
   710	                    unsafe { nv_rs_irq_bind(raw, &LIVE_IRQ_OPS, (self as *mut Self).cast()) }
   711	                };
   712	                if err == 0 {
   713	                    self.bound_irq_handle = raw;
   714	                    self.bound_irq_gen = gen;
   715	                    self.irq_handle = raw;
   716	                    let arm_err = unsafe { nv_rs_irq_arm(raw) };
   717	                    if arm_err != 0 {
   718	                        unsafe { nv_rs_bringup_note(self.pci, NOTE_IRQ_STORM, arm_err as u32) };
   719	                        self.disarm_pgraph_irq();
   720	                    }
   721	                } else {
   722	                    unsafe { nv_rs_bringup_note(self.pci, NOTE_IRQ_STORM, err as u32) };
   723	                }
   724	            }
   725	        } else {
   726	            unsafe { nv_rs_bringup_note(self.pci, NOTE_IRQ_STORM, self.irq_servicer.stuck_mask) };
   727	        }
   728	    }
   729	
   730	    /// Disarms all PMC interrupts and quiesces the bound Linux IRQ handle before teardown.
   731	    #[inline(never)]
   732	    pub fn disarm_pgraph_irq(&mut self) {
   733	        if !self.irq_handle.is_null() {
   734	            let handle = self.irq_handle;
   735	            self.irq_handle = core::ptr::null_mut();
   736	            unsafe {
   737	                let _ = nv_rs_irq_quiesce(handle);
   738	            }
   739	        }
   740	        if self.irq_armed && !self.pci.is_null() {
   741	            let _ = StormGuardedServicer::mask_all(self);
   742	        }
   743	        self.irq_armed = false;
   744	    }
   745	
   746	    /// Hardirq top-half entry for `StormGuardedServicer` (masks `0x1000` in `0x180`).
   747	    /// Uses `IrqTopIo` (`nv_rs_pci_*_irq`) so hard-IRQ context never acquires `p->access`.
   748	    #[inline(never)]
   749	    pub fn irq_top_half(&mut self) -> bool {
   750	        if !self.irq_armed || self.pci.is_null() {
   751	            return false;
   752	        }
   753	        let mut irq_io = IrqTopIo(self.pci);
   754	        let servicer = self.irq_servicer;
   755	        matches!(servicer.top_half(&mut irq_io), Ok(true))
   756	    }
   757	
   758	    /// Threaded bottom-half entry for `StormGuardedServicer` with storm-breaker telemetry.
   759	    #[inline(never)]
   760	    pub fn irq_thread_service(&mut self) {
  2358	                    }
  2359	                    unsafe { nv_rs_os_busy_us(1) };
  2360	                }
  2361	                let sched = self.rd32(SCHED_DISABLE_REG);
  2362	                self.wr32(SCHED_DISABLE_REG, sched & !self.used_runlists);
  2363	            }
  2364	            // 4. Unbind all channels ever bound (`_nv027719rm`: `0x800000 + 8*ch = 0`).
  2365	            for &ch in self.tracked_channels.as_slice() {
  2366	                self.wr32(CCSR_BASE + 8 * u64::from(ch), 0);
  2367	            }
  2368	            // If a replayable MMU fault (NV_PMC_INTR_0 bit 9 = 0x200) is pending, cancel
  2369	            // all stalled replayable faults globally (`REPLAY_CANCEL_GLOBAL` = 4 << 3) so
  2370	            // PGRAPH can drain and `gr_unload` never times out.
  2371	            if (self.rd32(0x100) & 0x200) != 0 {
  2372	                for _ in 0..10_000 {
  2373	                    if (self.rd32(0x10_0c80) & 0x00ff_0000) != 0 {
  2374	                        break;
  2375	                    }
  2376	                }
  2377	                self.wr32(0x10_0cb8, 0);
  2378	                self.wr32(0x10_0cec, 0);
  2379	                // TRIGGER | ALL_VA | ALL_PDB | REPLAY_CANCEL_GLOBAL (4<<3) | SYS_MEMBAR | ACK_GLOBALLY
  2380	                self.wr32(0x10_0cbc, 0x8000_00e3);
  2381	                for _ in 0..10_000 {
  2382	                    if (self.rd32(0x10_0c80) & 0x8000) != 0 {
  2383	                        break;
  2384	                    }
  2385	                }
  2386	            }
  2387	            // Acknowledge any pending FIFO runlist/PGRAPH interrupts so PGRAPH can go idle.
  2388	            let rl_evt = self.rd32(0x2a00);
  2389	            if rl_evt != 0 {
  2390	                self.wr32(0x2a00, rl_evt);
  2391	            }
  2392	            let gr_intr = self.rd32(0x40_0100);
  2393	            if gr_intr != 0 {
  2394	                self.wr32(0x40_0100, gr_intr);
  2395	            }
  2396	            let _ = self.rd32(0x2100);
  2397	            self.flush_bus();
  2398	            let _ = nv_rs_core::gpu::gr_golden::wait_gr_idle(self);
  2399	        }
  2400	        self.disarm_pgraph_irq();
  2401	        // Keep `bound_irq_handle` intact across deactivate/reactivate: `irq_adapter`
  2402	        // keeps `owner->context` bound to this `LiveEngine` slot and returns `-EBUSY`
  2403	        // on a second `nv_rs_irq_bind()` for the same handle (`arm_pgraph_irq` compares
  2404	        // `self.bound_irq_handle == raw`).
  2405	        if !self.pci.is_null() {
  2406	            for peer_id in 0..8usize {
  2407	                let slot = self.p2p_peers[peer_id];
  2408	                if slot.remote_gpu_id != 0 {
  2409	                    if slot.is_nvlink {
  2410	                        nv_rs_core::gpu::nvlink_gv100::clear_hshub_peer(self, peer_id as u8);
  2411	                    } else {
  2412	                        self.destroy_p2p_mailbox_slot(peer_id as u8);
  2413	                    }
  2414	                }
  2415	            }
  2416	        }
  2417	        for slot in self.p2p_peers.iter_mut() {
  2418	            unsafe { core::ptr::write_volatile(slot, P2pPeerSlot::empty()) };
  2419	        }
  2420	        self.nvlink_ready = false;
  2421	        self.nvlink_phy_init_done = false;
  2422	        for link in self.nvlink_links.iter_mut() {
  2423	            unsafe {
  2424	                core::ptr::write_volatile(
  2425	                    link,
  2426	                    nv_rs_core::gpu::nvlink::NvlinkLiveLinkInfo {
  2427	                        active: false,
  2428	                        remote_gpu_id: 0,
  2429	                        remote_link: 0,
  2430	                    },
  2431	                );
  2432	            }
  2433	        }
  2434	        self.used_runlists = 0;
  2435	        self.clear_and_free();
kernel-open/nvidia/gpu_owner.c:180:    err = nv_rs_gpu_first_open(&owner->key);
kernel-open/nvidia/gpu_owner.c:588:    return nv_rs_gpu_first_open(&owner->key);

exec
/bin/bash -c "python3 - <<'PY'
import struct
def bf(x):
 i=struct.unpack('I',struct.pack('f',x))[0]; return struct.unpack('f',struct.pack('I',(i+32767+((i>>16)&1))&0xffff0000))[0]
for i in range(100,2000):
 p=bf(i/100)
 for j in range(113,118):
  c=bf(p*j/100)
  ratio=abs(c-p)/p
  ref=bf(bf(abs(c-p))/p)
  if (ref<=.15)"'!=(ratio<=.15):
   print(p,c,ratio,ref);quit()
PY
nl -ba /mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src/core/safetensors.h | sed -n '"'61,79p'
grep -n -A6 'def time_snr_shift' /mnt/6tb/daraskDSH/harness/runtime/ComfyUI/comfy/model_sampling.py" in /mnt/6tb
 succeeded in 0ms:
1.09375 1.2578125 0.15 0.150390625
    61	    for (auto& kv : j.o) {
    62	      if (kv.first == "__metadata__") {
    63	        for (auto& m : kv.second.o) metadata[m.first] = m.second.s;
    64	        continue;
    65	      }
    66	      STTensor t;
    67	      t.dtype = st_dtype(kv.second["dtype"].s);
    68	      for (auto& s : kv.second["shape"].a) t.shape.push_back(s.i64());
    69	      auto& off = kv.second["data_offsets"].a;
    70	      t.data = base + off[0].i64();
    71	      t.nbytes = off[1].i64() - off[0].i64();
    72	      tensors.emplace(kv.first, std::move(t));
    73	    }
    74	  }
    75	  STFile(const STFile&) = delete;
    76	  ~STFile() {
    77	    if (map && map != MAP_FAILED) munmap(map, size);
    78	  }
    79	  bool has(const std::string& k) const { return tensors.count(k) > 0; }
289:def time_snr_shift(alpha, t):
290-    if alpha == 1.0:
291-        return t
292-    return alpha * t / (1 + (alpha - 1) * t)
293-
294-class ModelSamplingDiscreteFlow(torch.nn.Module):
295-    def __init__(self, model_config=None):

codex
**M5 remains open.** The per-GPU teardown now matches GPU ID `0` exactly, and both GPU-release callers use the already-locked variant correctly. Two paths still violate M5: shutdown calls teardown without the forwarding mutex, and first-open reads the session pool without that mutex and still uses a wildcard to decide whether to park or tear down.

### High

1. **Module shutdown trips the new lock assertion even with an empty session pool.** `nv_rs_rmapi_node_exit()` calls `nv_rs_rmapi_close(..., U64_MAX)` without taking `nv_rs_rmapi_lock`. Rust routes that sentinel directly to `teardown_all_gsp_sessions()`, which asserts ownership *before* checking for active sessions. Normal unload therefore reaches `WARN_ON_ONCE`, and `panic_on_warn` can turn it into a panic. The same caller is used during initialization unwind. Take the mutex around the shutdown close in C. [rmapi_node.c:1951](/mnt/6tb/nvdriver/kernel-open/nvidia/rmapi_node.c:1951) · [rmapi_node.rs:1644](/mnt/6tb/nvdriver/src/nvidia/kernel/rmapi_node.rs:1644) · [gsp_bringup.rs:1906](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1906) · [rmapi_node.c:461](/mnt/6tb/nvdriver/kernel-open/nvidia/rmapi_node.c:461)

2. **First-open still races session withdrawal and can report GPU 0 ready on another GPU’s session.** `run_gsp_live_session()` calls unlocked `has_active_session(gpu_id)`. For zero, that predicate accepts *any* active slot. If GPU 0’s session disappears between boot/reuse and this check, another live GPU can take GPU 0’s worker into `runtime_park_wait()`, which signals a successful open. The eventual exact teardown is a no-op for GPU 0. The boot reuse check is exact but also unlocked, as is the R595 free-slot scan identified in round 47. Use short forwarding-lock scopes for these reads and release the guard before parking. R595 live publication is currently gated off. [gsp_bringup.rs:1878](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1878) · [gsp_bringup.rs:1613](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1613) · [gpu_owner.c:220](/mnt/6tb/nvdriver/kernel-open/nvidia/gpu_owner.c:220) · [gsp_bringup.rs:3372](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3372) · [gsp_bringup.rs:2833](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2833) · [R595 gate:2421](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2421)

3. **GV100 deactivation still races RM ioctls after the GSP teardown returns.** The helper releases the forwarding mutex on return. The next statement mutates `LIVE_ENGINES`, and the following statements mutate the shared node’s GPU facts. An ioctl under the forwarding mutex can concurrently service all engines while deactivation clears and frees one engine’s state. This is a separate, pre-existing GV100 bug. The GSP portion of the GV100 path now takes the locks in the requested order. [rmapi_node.rs:819](/mnt/6tb/nvdriver/src/nvidia/kernel/rmapi_node.rs:819) · [rmapi_node.rs:1545](/mnt/6tb/nvdriver/src/nvidia/kernel/rmapi_node.rs:1545) · [rmapi_engine.rs:2435](/mnt/6tb/nvdriver/src/nvidia/kernel/rmapi_engine.rs:2435)

4. **GPU release can leave a parked worker advertising a destroyed session.** `freed` counts detached RM device objects. On last close with zero such objects, teardown is skipped. With `freed > 0`, release destroys the session but leaves `runtime_started` set, so the next open can return cached success without a session. This is the existing J4 lifecycle issue. Fixing the mutex variant preserves that behavior. [rmapi_node.rs:1835](/mnt/6tb/nvdriver/src/nvidia/kernel/rmapi_node.rs:1835) · [node.rs:1830](/mnt/6tb/nvdriver/src/nvidia/src/rmapi/node.rs:1830) · [gpu_owner.c:344](/mnt/6tb/nvdriver/kernel-open/nvidia/gpu_owner.c:344)

### Medium

5. **Heun and both DPM2 samplers advance the attention and cache schedules twice per outer step.** H3 increments `call` on every denoiser evaluation. These samplers make a second evaluation on every nonterminal step. With 50-step Heun, the counter reaches its final clamped index during outer step 25, so late-edge attention starts early and cache eligibility ends early. Pass the outer step index through the sampler. Euler and `res_multistep` each call the model once per step. [sample.cu:98](/mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src/models/h3/sample.cu:98) · [sample.cu:112](/mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src/models/h3/sample.cu:112) · [sampling.cu:319](/mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src/sampling/sampling.cu:319) · [sampling.cu:341](/mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src/sampling/sampling.cu:341)

6. **A cache hit can defeat an explicitly scheduled attention change.** Changing `use_sla` or `sla.keep` leaves the cached tail valid. For example, with 50 steps and `dense_last=10`, step 40 is cache-eligible. It can run block 0 dense and reuse blocks 1–49 from a sparse step. Force a full evaluation when the effective attention mode or keep ratio changes. SLA itself recomputes its top-k threshold from the current keep ratio on every call. [sample.cu:102](/mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src/models/h3/sample.cu:102) · [dit.cu:713](/mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src/models/h3/dit.cu:713) · [kitchen.cu:282](/mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src/models/h3/kitchen.cu:282)

7. **H3 silently ignores requested CFG and negative conditioning.** The gateway forwards `cfg` and `negative`, but `run_h3()` encodes only the positive prompt, leaves `o.cfg` at `1`, and always passes `nullptr` for the negative branch. A guided request therefore returns an unguided video. The lower-level sampler does create independent caches when supplied with a negative runner. [gateway main.py:291](/mnt/6tb/daraskDSH/plugins/automation-gateway/src/main.py:291) · [dsh_gen.cu:499](/mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src/dsh_gen.cu:499) · [dsh_gen.cu:575](/mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src/dsh_gen.cu:575) · [sample.cu:88](/mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src/models/h3/sample.cu:88)

8. **JSON boolean switches silently fall back to defaults.** `Job::num()` accepts numbers and strings, while the parser stores booleans in a distinct type. On `full`, `"block_cache": false`, `"sparse": false`, and `"vbvr": false` therefore all leave the corresponding feature enabled. This also invalidates an A/B comparison that uses JSON booleans to turn caching off. [dsh_gen.cu:62](/mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src/dsh_gen.cu:62) · [json.h:115](/mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src/core/json.h:115) · [dsh_gen.cu:523](/mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src/dsh_gen.cu:523) · [dsh_gen.cu:558](/mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src/dsh_gen.cu:558)

9. **The pi engine silently drops the fourth user LoRA when VBVR is enabled.** The job reader accepts four user LoRAs. `run_h3()` prepends the pi adapter and VBVR, then truncates the six entries to five. The job succeeds with the fourth requested LoRA absent. Apply the user limit before adding built-in adapters. [dsh_gen.cu:96](/mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src/dsh_gen.cu:96) · [dsh_gen.cu:522](/mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src/dsh_gen.cu:522)

10. **The gateway can reject a fully provisioned `full` or `turbo` job.** Its H3 readiness check requires the FL2VA base, *both* pi adapters, and VBVR for every video. A full job with its base and shared models installed is rejected if either unused pi adapter is absent. The native default is `full` at 50 steps, while the plugin manifest still advertises pi as the default. [gateway main.py:73](/mnt/6tb/daraskDSH/plugins/automation-gateway/src/main.py:73) · [gateway main.py:282](/mnt/6tb/daraskDSH/plugins/automation-gateway/src/main.py:282) · [dsh_gen.cu:442](/mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src/dsh_gen.cu:442) · [plugin.yaml:9](/mnt/6tb/daraskDSH/plugins/deepseek-gen/plugin.yaml:9)

### Low

11. **The native FBC decision differs from HyperDrive V4 at the threshold.** V4 evaluates the relative means in BF16 and clamps the denominator *mean*. Native accumulates FP32 row sums and clamps the *sum*. For constant BF16 residuals with previous `1.09375` and current `1.2578125`, native accepts at `0.15`, while V4 rounds the ratio to `0.150390625` and rejects. V4 also explicitly bypasses keyframe/reference layouts. Native enables caching on those layouts and includes conditioning rows only in the global score. The target-frame indexing itself is correct. [dit.cu:82](/mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src/models/h3/dit.cu:82) · [dit.cu:746](/mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src/models/h3/dit.cu:746) · [V4 metric:25](/tmp/claude-1000/-mnt-6tb-nvdriver/1a833801-850e-4e84-ae13-d90ee6f3a96a/scratchpad/ext/NoiraDEVILNodes/NoiraDEVIL_H3_HyperDriveV4/cache_core.py:25) · [V4 layout guard:89](/tmp/claude-1000/-mnt-6tb-nvdriver/1a833801-850e-4e84-ae13-d90ee6f3a96a/scratchpad/ext/NoiraDEVILNodes/NoiraDEVIL_H3_HyperDriveV4/__init__.py:89)

12. **Whole-tensor adapter replacements validate only element count.** A transposed, same-size `proj_out.weight` is accepted and interpreted in the destination layout. LakonLab validates the full logical shape. Both installed adapters pass the stricter check. [lora.cu:84](/mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src/models/h3/lora.cu:84) · [LakonLab loader:583](/tmp/claude-1000/-mnt-6tb-nvdriver/1a833801-850e-4e84-ae13-d90ee6f3a96a/scratchpad/ext/ComfyUI-piFlow/modules/loader_utils.py:583)

**Other requested checks.** Both C GPU-release sites hold `nv_rs_rmapi_lock` and call the locked variant. The diagnostic branch calls the acquiring variant without that mutex. The GSP worker and GV100 stop paths reacquire `rm_api` before taking the forwarding mutex. I found no recursive acquisition in those paths. [file release:1150](/mnt/6tb/nvdriver/kernel-open/nvidia/rmapi_node.c:1150) · [kernel release:1845](/mnt/6tb/nvdriver/kernel-open/nvidia/rmapi_node.c:1845) · [park return:242](/mnt/6tb/nvdriver/kernel-open/nvidia/gpu_owner.c:242) · [GV100 caller:757](/mnt/6tb/nvdriver/src/nvidia/kernel/bar1_bringup.rs:757)

The `h0` copies and residual subtraction are ordered on the same stream. `swap(prev,res)` runs only after a full evaluation, and `heads()` consumes the reconstructed hidden state plus current-step data. Each cache decision does allocate a host vector, copy `8 × seq` bytes, and synchronize the compute stream once per eligible branch. That cost is visible in source and was not benchmarked here. [dit.cu:632](/mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src/models/h3/dit.cu:632) · [dit.cu:720](/mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src/models/h3/dit.cu:720) · [dit.cu:738](/mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src/models/h3/dit.cu:738)

I matched all **150 LoRA pairs and 57 whole-tensor replacements in each installed pi adapter** against the base checkpoint headers. The fc1 swap is on the merged delta’s output halves, and changing adapters restores the recorded whole-tensor keys from the base. The shift-12 pi schedules agree with the pi-H3 1.5 workflow to FP32 rounding: `[1, 6/7, 0]` for two steps and `[1, 30/31, 9/10, 2/3, 0]` for four. This was a read-only source and checkpoint-header review with no module or CUDA execution. [lora.cu:96](/mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src/models/h3/lora.cu:96) · [lora.cu:157](/mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src/models/h3/lora.cu:157) · [dsh_gen.cu:374](/mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src/dsh_gen.cu:374) · [piFlow scheduler:4](/tmp/claude-1000/-mnt-6tb-nvdriver/1a833801-850e-4e84-ae13-d90ee6f3a96a/scratchpad/ext/ComfyUI-piFlow/piflow_scheduler.py:4) · [ComfyUI percent_to_sigma:331](/mnt/6tb/daraskDSH/harness/runtime/ComfyUI/comfy/model_sampling.py:331)
tokens used
146,746
**M5 remains open.** The per-GPU teardown now matches GPU ID `0` exactly, and both GPU-release callers use the already-locked variant correctly. Two paths still violate M5: shutdown calls teardown without the forwarding mutex, and first-open reads the session pool without that mutex and still uses a wildcard to decide whether to park or tear down.

### High

1. **Module shutdown trips the new lock assertion even with an empty session pool.** `nv_rs_rmapi_node_exit()` calls `nv_rs_rmapi_close(..., U64_MAX)` without taking `nv_rs_rmapi_lock`. Rust routes that sentinel directly to `teardown_all_gsp_sessions()`, which asserts ownership *before* checking for active sessions. Normal unload therefore reaches `WARN_ON_ONCE`, and `panic_on_warn` can turn it into a panic. The same caller is used during initialization unwind. Take the mutex around the shutdown close in C. [rmapi_node.c:1951](/mnt/6tb/nvdriver/kernel-open/nvidia/rmapi_node.c:1951) · [rmapi_node.rs:1644](/mnt/6tb/nvdriver/src/nvidia/kernel/rmapi_node.rs:1644) · [gsp_bringup.rs:1906](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1906) · [rmapi_node.c:461](/mnt/6tb/nvdriver/kernel-open/nvidia/rmapi_node.c:461)

2. **First-open still races session withdrawal and can report GPU 0 ready on another GPU’s session.** `run_gsp_live_session()` calls unlocked `has_active_session(gpu_id)`. For zero, that predicate accepts *any* active slot. If GPU 0’s session disappears between boot/reuse and this check, another live GPU can take GPU 0’s worker into `runtime_park_wait()`, which signals a successful open. The eventual exact teardown is a no-op for GPU 0. The boot reuse check is exact but also unlocked, as is the R595 free-slot scan identified in round 47. Use short forwarding-lock scopes for these reads and release the guard before parking. R595 live publication is currently gated off. [gsp_bringup.rs:1878](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1878) · [gsp_bringup.rs:1613](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:1613) · [gpu_owner.c:220](/mnt/6tb/nvdriver/kernel-open/nvidia/gpu_owner.c:220) · [gsp_bringup.rs:3372](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:3372) · [gsp_bringup.rs:2833](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2833) · [R595 gate:2421](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2421)

3. **GV100 deactivation still races RM ioctls after the GSP teardown returns.** The helper releases the forwarding mutex on return. The next statement mutates `LIVE_ENGINES`, and the following statements mutate the shared node’s GPU facts. An ioctl under the forwarding mutex can concurrently service all engines while deactivation clears and frees one engine’s state. This is a separate, pre-existing GV100 bug. The GSP portion of the GV100 path now takes the locks in the requested order. [rmapi_node.rs:819](/mnt/6tb/nvdriver/src/nvidia/kernel/rmapi_node.rs:819) · [rmapi_node.rs:1545](/mnt/6tb/nvdriver/src/nvidia/kernel/rmapi_node.rs:1545) · [rmapi_engine.rs:2435](/mnt/6tb/nvdriver/src/nvidia/kernel/rmapi_engine.rs:2435)

4. **GPU release can leave a parked worker advertising a destroyed session.** `freed` counts detached RM device objects. On last close with zero such objects, teardown is skipped. With `freed > 0`, release destroys the session but leaves `runtime_started` set, so the next open can return cached success without a session. This is the existing J4 lifecycle issue. Fixing the mutex variant preserves that behavior. [rmapi_node.rs:1835](/mnt/6tb/nvdriver/src/nvidia/kernel/rmapi_node.rs:1835) · [node.rs:1830](/mnt/6tb/nvdriver/src/nvidia/src/rmapi/node.rs:1830) · [gpu_owner.c:344](/mnt/6tb/nvdriver/kernel-open/nvidia/gpu_owner.c:344)

### Medium

5. **Heun and both DPM2 samplers advance the attention and cache schedules twice per outer step.** H3 increments `call` on every denoiser evaluation. These samplers make a second evaluation on every nonterminal step. With 50-step Heun, the counter reaches its final clamped index during outer step 25, so late-edge attention starts early and cache eligibility ends early. Pass the outer step index through the sampler. Euler and `res_multistep` each call the model once per step. [sample.cu:98](/mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src/models/h3/sample.cu:98) · [sample.cu:112](/mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src/models/h3/sample.cu:112) · [sampling.cu:319](/mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src/sampling/sampling.cu:319) · [sampling.cu:341](/mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src/sampling/sampling.cu:341)

6. **A cache hit can defeat an explicitly scheduled attention change.** Changing `use_sla` or `sla.keep` leaves the cached tail valid. For example, with 50 steps and `dense_last=10`, step 40 is cache-eligible. It can run block 0 dense and reuse blocks 1–49 from a sparse step. Force a full evaluation when the effective attention mode or keep ratio changes. SLA itself recomputes its top-k threshold from the current keep ratio on every call. [sample.cu:102](/mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src/models/h3/sample.cu:102) · [dit.cu:713](/mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src/models/h3/dit.cu:713) · [kitchen.cu:282](/mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src/models/h3/kitchen.cu:282)

7. **H3 silently ignores requested CFG and negative conditioning.** The gateway forwards `cfg` and `negative`, but `run_h3()` encodes only the positive prompt, leaves `o.cfg` at `1`, and always passes `nullptr` for the negative branch. A guided request therefore returns an unguided video. The lower-level sampler does create independent caches when supplied with a negative runner. [gateway main.py:291](/mnt/6tb/daraskDSH/plugins/automation-gateway/src/main.py:291) · [dsh_gen.cu:499](/mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src/dsh_gen.cu:499) · [dsh_gen.cu:575](/mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src/dsh_gen.cu:575) · [sample.cu:88](/mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src/models/h3/sample.cu:88)

8. **JSON boolean switches silently fall back to defaults.** `Job::num()` accepts numbers and strings, while the parser stores booleans in a distinct type. On `full`, `"block_cache": false`, `"sparse": false`, and `"vbvr": false` therefore all leave the corresponding feature enabled. This also invalidates an A/B comparison that uses JSON booleans to turn caching off. [dsh_gen.cu:62](/mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src/dsh_gen.cu:62) · [json.h:115](/mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src/core/json.h:115) · [dsh_gen.cu:523](/mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src/dsh_gen.cu:523) · [dsh_gen.cu:558](/mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src/dsh_gen.cu:558)

9. **The pi engine silently drops the fourth user LoRA when VBVR is enabled.** The job reader accepts four user LoRAs. `run_h3()` prepends the pi adapter and VBVR, then truncates the six entries to five. The job succeeds with the fourth requested LoRA absent. Apply the user limit before adding built-in adapters. [dsh_gen.cu:96](/mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src/dsh_gen.cu:96) · [dsh_gen.cu:522](/mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src/dsh_gen.cu:522)

10. **The gateway can reject a fully provisioned `full` or `turbo` job.** Its H3 readiness check requires the FL2VA base, *both* pi adapters, and VBVR for every video. A full job with its base and shared models installed is rejected if either unused pi adapter is absent. The native default is `full` at 50 steps, while the plugin manifest still advertises pi as the default. [gateway main.py:73](/mnt/6tb/daraskDSH/plugins/automation-gateway/src/main.py:73) · [gateway main.py:282](/mnt/6tb/daraskDSH/plugins/automation-gateway/src/main.py:282) · [dsh_gen.cu:442](/mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src/dsh_gen.cu:442) · [plugin.yaml:9](/mnt/6tb/daraskDSH/plugins/deepseek-gen/plugin.yaml:9)

### Low

11. **The native FBC decision differs from HyperDrive V4 at the threshold.** V4 evaluates the relative means in BF16 and clamps the denominator *mean*. Native accumulates FP32 row sums and clamps the *sum*. For constant BF16 residuals with previous `1.09375` and current `1.2578125`, native accepts at `0.15`, while V4 rounds the ratio to `0.150390625` and rejects. V4 also explicitly bypasses keyframe/reference layouts. Native enables caching on those layouts and includes conditioning rows only in the global score. The target-frame indexing itself is correct. [dit.cu:82](/mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src/models/h3/dit.cu:82) · [dit.cu:746](/mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src/models/h3/dit.cu:746) · [V4 metric:25](/tmp/claude-1000/-mnt-6tb-nvdriver/1a833801-850e-4e84-ae13-d90ee6f3a96a/scratchpad/ext/NoiraDEVILNodes/NoiraDEVIL_H3_HyperDriveV4/cache_core.py:25) · [V4 layout guard:89](/tmp/claude-1000/-mnt-6tb-nvdriver/1a833801-850e-4e84-ae13-d90ee6f3a96a/scratchpad/ext/NoiraDEVILNodes/NoiraDEVIL_H3_HyperDriveV4/__init__.py:89)

12. **Whole-tensor adapter replacements validate only element count.** A transposed, same-size `proj_out.weight` is accepted and interpreted in the destination layout. LakonLab validates the full logical shape. Both installed adapters pass the stricter check. [lora.cu:84](/mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src/models/h3/lora.cu:84) · [LakonLab loader:583](/tmp/claude-1000/-mnt-6tb-nvdriver/1a833801-850e-4e84-ae13-d90ee6f3a96a/scratchpad/ext/ComfyUI-piFlow/modules/loader_utils.py:583)

**Other requested checks.** Both C GPU-release sites hold `nv_rs_rmapi_lock` and call the locked variant. The diagnostic branch calls the acquiring variant without that mutex. The GSP worker and GV100 stop paths reacquire `rm_api` before taking the forwarding mutex. I found no recursive acquisition in those paths. [file release:1150](/mnt/6tb/nvdriver/kernel-open/nvidia/rmapi_node.c:1150) · [kernel release:1845](/mnt/6tb/nvdriver/kernel-open/nvidia/rmapi_node.c:1845) · [park return:242](/mnt/6tb/nvdriver/kernel-open/nvidia/gpu_owner.c:242) · [GV100 caller:757](/mnt/6tb/nvdriver/src/nvidia/kernel/bar1_bringup.rs:757)

The `h0` copies and residual subtraction are ordered on the same stream. `swap(prev,res)` runs only after a full evaluation, and `heads()` consumes the reconstructed hidden state plus current-step data. Each cache decision does allocate a host vector, copy `8 × seq` bytes, and synchronize the compute stream once per eligible branch. That cost is visible in source and was not benchmarked here. [dit.cu:632](/mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src/models/h3/dit.cu:632) · [dit.cu:720](/mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src/models/h3/dit.cu:720) · [dit.cu:738](/mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src/models/h3/dit.cu:738)

I matched all **150 LoRA pairs and 57 whole-tensor replacements in each installed pi adapter** against the base checkpoint headers. The fc1 swap is on the merged delta’s output halves, and changing adapters restores the recorded whole-tensor keys from the base. The shift-12 pi schedules agree with the pi-H3 1.5 workflow to FP32 rounding: `[1, 6/7, 0]` for two steps and `[1, 30/31, 9/10, 2/3, 0]` for four. This was a read-only source and checkpoint-header review with no module or CUDA execution. [lora.cu:96](/mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src/models/h3/lora.cu:96) · [lora.cu:157](/mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src/models/h3/lora.cu:157) · [dsh_gen.cu:374](/mnt/6tb/daraskDSH/plugins/deepseek-gen/engine/src/dsh_gen.cu:374) · [piFlow scheduler:4](/tmp/claude-1000/-mnt-6tb-nvdriver/1a833801-850e-4e84-ae13-d90ee6f3a96a/scratchpad/ext/ComfyUI-piFlow/piflow_scheduler.py:4) · [ComfyUI percent_to_sigma:331](/mnt/6tb/daraskDSH/harness/runtime/ComfyUI/comfy/model_sampling.py:331)
