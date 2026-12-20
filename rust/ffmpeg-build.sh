#!/usr/bin/env bash
# Rebuilds com.heosan.sedpanel/py/ffmpeg.exe (FFmpeg 8.1, LGPL, static).
# Requires MSYS2 MinGW64 with libdav1d. Place the ffmpeg-8.1 source tree next to
# this script, then run it from an MSYS2 MinGW64 shell.
set -e
export MSYSTEM=MINGW64
export PATH=/mingw64/bin:$PATH
export PKG_CONFIG_PATH=/mingw64/lib/pkgconfig
cd "$(dirname "$0")/ffmpeg-8.1"
./configure \
  --prefix=/mingw64 \
  --target-os=mingw32 --arch=x86_64 \
  --enable-static --disable-shared \
  --disable-autodetect --disable-doc --disable-network --disable-debug \
  --disable-everything \
  --enable-ffmpeg \
  --enable-avcodec --enable-avformat --enable-avfilter --enable-swscale --enable-swresample \
  --enable-libdav1d --pkg-config-flags=--static \
  --enable-protocol=file,pipe \
  --enable-demuxer=mov,matroska,avi,mpegts,mpegps,flv,asf,mxf,image2,wav,mp3,aac,ogg,dv,rawvideo,h264,hevc,mpegvideo,gif,webm \
  --enable-decoder=h264,hevc,libdav1d,vp8,vp9,mpeg4,mpeg2video,mpeg1video,prores,dnxhd,dvvideo,rawvideo,mjpeg,png,tiff,bmp,gif,webp,wmv3,vc1,h263,h263p,theora,ffv1,huffyuv,utvideo,lagarith,cfhd,rv40,rv30,msmpeg4v3,msmpeg4v2,msmpeg4v1,flv,jpeg2000,qtrle,rpza,cinepak,svq3,vp6f,vc1image,wmv2,h261,aic,wmv1,exr,targa,sgi,pcx,wmv3image \
  --enable-parser=h264,hevc,av1,mpeg4video,mpegvideo,vc1,vp3,vp8,vp9,dnxhd,mjpeg,png,bmp,gif,webp,mpeg4,flv,h263 \
  --enable-encoder=mjpeg \
  --enable-muxer=image2,image2pipe,null \
  --enable-filter=scale,select,format,fps,setpts,trim,crop,transpose,hflip,vflip,pad \
  --extra-cflags="-O2" --extra-ldflags="-static -static-libgcc"
make -j"$(nproc)"
strip ffmpeg.exe
