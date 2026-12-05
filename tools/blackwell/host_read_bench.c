// Host-side model-load read benchmark: residency (mincore), buffered and O_DIRECT reads.
#define _GNU_SOURCE
#include <fcntl.h>
#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <sys/stat.h>
#include <time.h>
#include <unistd.h>
static double now(void){struct timespec t;clock_gettime(CLOCK_MONOTONIC,&t);return t.tv_sec+t.tv_nsec*1e-9;}
static const char*path; static size_t fsz, lim, chunk; static int direct, nthr;
static size_t next_off; static pthread_mutex_t mu=PTHREAD_MUTEX_INITIALIZER;
static void* worker(void*a){ int fd=open(path,O_RDONLY|(direct?O_DIRECT:0)); char*buf=aligned_alloc(4096,chunk); memset(buf,0,chunk);
 for(;;){pthread_mutex_lock(&mu);size_t o=next_off;next_off+=chunk;pthread_mutex_unlock(&mu); if(o>=lim)break; size_t n=lim-o<chunk?lim-o:chunk; n=(n+4095)&~4095UL;
  size_t g=0; while(g<n){ssize_t r=pread(fd,buf+g,n-g,o+g); if(r<=0)break; g+=r;} }
 free(buf); close(fd); return 0;}
int main(int c,char**v){ path=v[1]; const char*mode=v[2]; lim=strtoull(v[3],0,10)<<20; nthr=c>4?atoi(v[4]):1; chunk=(c>5?strtoull(v[5],0,10):64)<<20;
 struct stat st; stat(path,&st); fsz=st.st_size; if(!lim||lim>fsz)lim=fsz;
 if(!strcmp(mode,"resid")){int fd=open(path,O_RDONLY);void*p=mmap(0,fsz,PROT_READ,MAP_SHARED,fd,0);size_t np=(fsz+4095)/4096;unsigned char*vec=malloc(np);mincore(p,fsz,vec);size_t r=0;for(size_t i=0;i<np;i++)r+=vec[i]&1;printf("%s resident %.1f%% of %.2f GB\n",path,100.0*r/np,fsz/1e9);return 0;}
 direct=!strcmp(mode,"direct"); double t=now(); pthread_t th[64]; for(int i=0;i<nthr;i++)pthread_create(&th[i],0,worker,0); for(int i=0;i<nthr;i++)pthread_join(th[i],0);
 double dt=now()-t; printf("%s %s thr=%d chunk=%zuMiB %.2f GB in %.3f s = %.2f GB/s\n",path,mode,nthr,chunk>>20,lim/1e9,dt,lim/1e9/dt); return 0;}
