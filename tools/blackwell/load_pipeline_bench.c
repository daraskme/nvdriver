// Model-load pipeline benchmark: file -> pinned staging -> VRAM ring, Driver API only.
#define _GNU_SOURCE
#include <cuda.h>
#include <fcntl.h>
#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include <unistd.h>
#define CK(x) do{CUresult r_=(x); if(r_){const char*s;cuGetErrorString(r_,&s);fprintf(stderr,"%s:%d %s\n",__FILE__,__LINE__,s);exit(1);}}while(0)
static double now(void){struct timespec t;clock_gettime(CLOCK_MONOTONIC,&t);return t.tv_sec+t.tv_nsec*1e-9;}
static const char*path; static size_t lim, piece; static int direct, nthr, reg; static CUcontext ctx; static CUdeviceptr ring; static const size_t RING=1ull<<30;
static size_t next_off; static pthread_mutex_t mu=PTHREAD_MUTEX_INITIALIZER; static double alloc_s;
static void* worker(void*a){ CK(cuCtxSetCurrent(ctx)); int fd=open(path,O_RDONLY|(direct?O_DIRECT:0)); if(fd<0){perror("open");exit(1);}
 CUstream st; CK(cuStreamCreate(&st,CU_STREAM_NON_BLOCKING)); char*buf[2]; CUevent ev[2]; int used[2]={0,0};
 double t=now(); for(int i=0;i<2;i++){ if(reg){buf[i]=aligned_alloc(4096,piece); memset(buf[i],0,piece); CK(cuMemHostRegister(buf[i],piece,0));} else CK(cuMemHostAlloc((void**)&buf[i],piece,0)); CK(cuEventCreate(&ev[i],CU_EVENT_DISABLE_TIMING)); }
 pthread_mutex_lock(&mu); alloc_s+=now()-t; pthread_mutex_unlock(&mu);
 int b=0; for(;;){ pthread_mutex_lock(&mu); size_t o=next_off; next_off+=piece; pthread_mutex_unlock(&mu); if(o>=lim)break;
  size_t n=lim-o<piece?lim-o:piece; size_t rn=(n+4095)&~4095UL; if(used[b])CK(cuEventSynchronize(ev[b]));
  size_t g=0; while(g<rn){ssize_t r=pread(fd,buf[b]+g,rn-g,o+g); if(r<0){perror("pread");exit(1);} if(r==0)break; g+=r;}
  CK(cuMemcpyHtoDAsync(ring+(o%RING),buf[b],n,st)); CK(cuEventRecord(ev[b],st)); used[b]=1; b^=1; }
 CK(cuStreamSynchronize(st)); for(int i=0;i<2;i++){ if(reg){cuMemHostUnregister(buf[i]);free(buf[i]);} else cuMemFreeHost(buf[i]); } close(fd); return 0;}
int main(int c,char**v){ if(c<6){fprintf(stderr,"lb file buf|direct MiB threads pieceMiB [reg] [cold]\n");return 2;}
 path=v[1]; direct=!strcmp(v[2],"direct"); lim=strtoull(v[3],0,10)<<20; nthr=atoi(v[4]); piece=strtoull(v[5],0,10)<<20; reg=c>6&&atoi(v[6]); int cold=c>7&&atoi(v[7]);
 if(cold){int fd=open(path,O_RDONLY); posix_fadvise(fd,0,0,POSIX_FADV_DONTNEED); close(fd);}
 double t0=now(); CK(cuInit(0)); double t1=now(); CUdevice d; CK(cuDeviceGet(&d,0)); CK(cuDevicePrimaryCtxRetain(&ctx,d)); CK(cuCtxSetCurrent(ctx)); double t2=now();
 CK(cuMemAlloc(&ring,RING)); double t3=now(); pthread_t th[64]; for(int i=0;i<nthr;i++)pthread_create(&th[i],0,worker,0); for(int i=0;i<nthr;i++)pthread_join(th[i],0); double t4=now();
 printf("{\"mode\":\"%s%s\",\"cold\":%d,\"thr\":%d,\"piece_mib\":%zu,\"gb\":%.2f,\"cuinit_ms\":%.1f,\"ctx_ms\":%.1f,\"vram_alloc_ms\":%.2f,\"pin_ms_sum\":%.1f,\"load_s\":%.3f,\"gbps\":%.2f,\"total_s\":%.3f}\n",
  v[2],reg?"+reg":"",cold,nthr,piece>>20,lim/1e9,(t1-t0)*1e3,(t2-t1)*1e3,(t3-t2)*1e3,alloc_s*1e3,t4-t3,lim/1e9/(t4-t3),t4-t0);
 cuMemFree(ring); cuDevicePrimaryCtxRelease(d); return 0;}
