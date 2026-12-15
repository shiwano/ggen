#include <cstdint>
#include <cstring>
#include <new>
#include <vector>

#include "mkvmuxer/mkvmuxer.h"
#include "mkvparser/mkvparser.h"
#include "vpx/vp8cx.h"
#include "vpx/vp8dx.h"
#include "vpx/vpx_decoder.h"
#include "vpx/vpx_encoder.h"

namespace {

typedef int (*ggen_write_fn)(void* context, const uint8_t* data, size_t size);
typedef int (*ggen_seek_fn)(void* context, uint64_t position);

class CallbackWriter : public mkvmuxer::IMkvWriter {
 public:
  CallbackWriter(ggen_write_fn write, ggen_seek_fn seek, void* context)
      : write_(write), seek_(seek), context_(context) {}
  mkvmuxer::int32 Write(const void* buf, mkvmuxer::uint32 len) override {
    if (write_(context_, static_cast<const uint8_t*>(buf), len) != 0) return -1;
    position_ += len;
    return 0;
  }
  mkvmuxer::int64 Position() const override { return static_cast<mkvmuxer::int64>(position_); }
  mkvmuxer::int32 Position(mkvmuxer::int64 position) override {
    if (position < 0 || seek_(context_, static_cast<uint64_t>(position)) != 0) return -1;
    position_ = static_cast<uint64_t>(position);
    return 0;
  }
  bool Seekable() const override { return true; }
  void ElementStartNotify(mkvmuxer::uint64, mkvmuxer::int64) override {}

 private:
  ggen_write_fn write_;
  ggen_seek_fn seek_;
  void* context_;
  uint64_t position_ = 0;
};

typedef int (*ggen_read_fn)(void* context, uint64_t position, size_t size, uint8_t* buffer);

class CallbackReader : public mkvparser::IMkvReader {
 public:
  CallbackReader(ggen_read_fn read, void* context, uint64_t size)
      : read_(read), context_(context), size_(size) {}
  int Read(long long pos, long len, unsigned char* buf) override {
    if (pos < 0 || len < 0 || static_cast<unsigned long long>(pos) + len > size_) return -1;
    return read_(context_, static_cast<uint64_t>(pos), static_cast<size_t>(len), buf);
  }
  int Length(long long* total, long long* available) override {
    if (total) *total = static_cast<long long>(size_);
    if (available) *available = static_cast<long long>(size_);
    return 0;
  }

 private:
  ggen_read_fn read_;
  void* context_;
  uint64_t size_;
};

}  // namespace

extern "C" {

struct ggen_vp8_encoder {
  vpx_codec_ctx_t codec;
  vpx_image_t image;
  vpx_codec_iter_t iter;
};

ggen_vp8_encoder* ggen_vp8_encoder_new(unsigned width, unsigned height, int timebase_den,
                                       unsigned threads, int cq_level, int cpu_used,
                                       unsigned kf_max_dist) {
  vpx_codec_enc_cfg_t cfg;
  if (vpx_codec_enc_config_default(vpx_codec_vp8_cx(), &cfg, 0) != VPX_CODEC_OK) return nullptr;
  cfg.g_w = width;
  cfg.g_h = height;
  cfg.g_timebase.num = 1;
  cfg.g_timebase.den = timebase_den;
  cfg.g_threads = threads;
  cfg.g_lag_in_frames = 0;
  cfg.rc_end_usage = VPX_CQ;
  cfg.rc_target_bitrate = 50000;
  cfg.rc_min_quantizer = 0;
  cfg.rc_max_quantizer = 63;
  cfg.kf_mode = VPX_KF_AUTO;
  cfg.kf_max_dist = kf_max_dist;
  ggen_vp8_encoder* encoder = new (std::nothrow) ggen_vp8_encoder();
  if (!encoder) return nullptr;
  if (vpx_codec_enc_init(&encoder->codec, vpx_codec_vp8_cx(), &cfg, 0) != VPX_CODEC_OK) {
    delete encoder;
    return nullptr;
  }
  if (vpx_codec_control(&encoder->codec, VP8E_SET_CQ_LEVEL, cq_level) != VPX_CODEC_OK ||
      vpx_codec_control(&encoder->codec, VP8E_SET_CPUUSED, cpu_used) != VPX_CODEC_OK ||
      vpx_codec_control(&encoder->codec, VP8E_SET_TOKEN_PARTITIONS, VP8_FOUR_TOKENPARTITION) !=
          VPX_CODEC_OK) {
    vpx_codec_destroy(&encoder->codec);
    delete encoder;
    return nullptr;
  }
  if (!vpx_img_alloc(&encoder->image, VPX_IMG_FMT_I420, width, height, 1)) {
    vpx_codec_destroy(&encoder->codec);
    delete encoder;
    return nullptr;
  }
  return encoder;
}

int ggen_vp8_encode(ggen_vp8_encoder* encoder, uint8_t* y, uint8_t* u, uint8_t* v,
                    int64_t pts, unsigned long duration) {
  vpx_image_t* image = nullptr;
  if (y) {
    image = &encoder->image;
    image->planes[VPX_PLANE_Y] = y;
    image->planes[VPX_PLANE_U] = u;
    image->planes[VPX_PLANE_V] = v;
    image->stride[VPX_PLANE_Y] = static_cast<int>(image->d_w);
    image->stride[VPX_PLANE_U] = static_cast<int>((image->d_w + 1) / 2);
    image->stride[VPX_PLANE_V] = static_cast<int>((image->d_w + 1) / 2);
  }
  encoder->iter = nullptr;
  return vpx_codec_encode(&encoder->codec, image, pts, duration, 0, VPX_DL_GOOD_QUALITY) ==
                 VPX_CODEC_OK
             ? 0
             : -1;
}

int ggen_vp8_packet(ggen_vp8_encoder* encoder, const uint8_t** data, size_t* size,
                    int64_t* pts, int* key) {
  const vpx_codec_cx_pkt_t* packet;
  while ((packet = vpx_codec_get_cx_data(&encoder->codec, &encoder->iter))) {
    if (packet->kind != VPX_CODEC_CX_FRAME_PKT) continue;
    *data = static_cast<const uint8_t*>(packet->data.frame.buf);
    *size = packet->data.frame.sz;
    *pts = packet->data.frame.pts;
    *key = (packet->data.frame.flags & VPX_FRAME_IS_KEY) != 0;
    return 1;
  }
  return 0;
}

void ggen_vp8_encoder_free(ggen_vp8_encoder* encoder) {
  vpx_img_free(&encoder->image);
  vpx_codec_destroy(&encoder->codec);
  delete encoder;
}

struct ggen_vpx_decoder {
  vpx_codec_ctx_t codec;
  vpx_codec_iter_t iter;
};

struct ggen_vpx_image {
  unsigned width;
  unsigned height;
  const uint8_t* planes[3];
  int strides[3];
  unsigned x_chroma_shift;
  unsigned y_chroma_shift;
  int bt709;
  int full_range;
  int supported;
};

ggen_vpx_decoder* ggen_vpx_decoder_new(int vp9, unsigned threads) {
  ggen_vpx_decoder* decoder = new (std::nothrow) ggen_vpx_decoder();
  if (!decoder) return nullptr;
  vpx_codec_dec_cfg_t cfg = {threads, 0, 0};
  if (vpx_codec_dec_init(&decoder->codec, vp9 ? vpx_codec_vp9_dx() : vpx_codec_vp8_dx(), &cfg,
                         0) != VPX_CODEC_OK) {
    delete decoder;
    return nullptr;
  }
  return decoder;
}

int ggen_vpx_decode(ggen_vpx_decoder* decoder, const uint8_t* data, size_t size) {
  decoder->iter = nullptr;
  return vpx_codec_decode(&decoder->codec, data, static_cast<unsigned>(size), nullptr, 0) ==
                 VPX_CODEC_OK
             ? 0
             : -1;
}

int ggen_vpx_frame(ggen_vpx_decoder* decoder, ggen_vpx_image* out) {
  vpx_image_t* image = vpx_codec_get_frame(&decoder->codec, &decoder->iter);
  if (!image) return 0;
  out->width = image->d_w;
  out->height = image->d_h;
  for (int i = 0; i < 3; ++i) {
    out->planes[i] = image->planes[i];
    out->strides[i] = image->stride[i];
  }
  out->x_chroma_shift = image->x_chroma_shift;
  out->y_chroma_shift = image->y_chroma_shift;
  out->bt709 = image->cs == VPX_CS_BT_709;
  out->full_range = image->range == VPX_CR_FULL_RANGE;
  out->supported = (image->fmt & VPX_IMG_FMT_HIGHBITDEPTH) == 0 &&
                   (image->fmt == VPX_IMG_FMT_I420 || image->fmt == VPX_IMG_FMT_I422 ||
                    image->fmt == VPX_IMG_FMT_I444 || image->fmt == VPX_IMG_FMT_I440);
  return 1;
}

void ggen_vpx_decoder_free(ggen_vpx_decoder* decoder) {
  vpx_codec_destroy(&decoder->codec);
  delete decoder;
}

struct ggen_webm_muxer {
  CallbackWriter writer;
  mkvmuxer::Segment segment;
  uint64_t video;
  uint64_t audio;
};

ggen_webm_muxer* ggen_webm_muxer_new(ggen_write_fn write, ggen_seek_fn seek, void* context,
                                     int width, int height, uint64_t frame_duration_ns,
                                     int channels, int sample_rate,
                                     const uint8_t* codec_private, size_t private_size) {
  ggen_webm_muxer* muxer =
      new (std::nothrow) ggen_webm_muxer{CallbackWriter(write, seek, context), {}, 0, 0};
  if (!muxer) return nullptr;
  mkvmuxer::Segment& segment = muxer->segment;
  bool ok = segment.Init(&muxer->writer);
  segment.set_mode(mkvmuxer::Segment::kFile);
  segment.OutputCues(true);
  muxer->video = ok ? segment.AddVideoTrack(width, height, 1) : 0;
  mkvmuxer::VideoTrack* video =
      static_cast<mkvmuxer::VideoTrack*>(segment.GetTrackByNumber(muxer->video));
  ok = video != nullptr;
  if (ok) {
    video->set_uid(1);
    video->set_codec_id(mkvmuxer::Tracks::kVp8CodecId);
    video->set_default_duration(frame_duration_ns);
    ok = segment.CuesTrack(muxer->video);
  }
  if (ok && channels > 0) {
    muxer->audio = segment.AddAudioTrack(sample_rate, channels, 2);
    mkvmuxer::AudioTrack* audio =
        static_cast<mkvmuxer::AudioTrack*>(segment.GetTrackByNumber(muxer->audio));
    ok = audio != nullptr && audio->SetCodecPrivate(codec_private, private_size);
    if (ok) audio->set_uid(2);
  }
  if (!ok) {
    delete muxer;
    return nullptr;
  }
  return muxer;
}

int ggen_webm_muxer_add(ggen_webm_muxer* muxer, int audio, const uint8_t* data, size_t size,
                        uint64_t timestamp_ns, int key, int64_t discard_padding_ns) {
  mkvmuxer::Frame frame;
  if (!frame.Init(data, size)) return -1;
  frame.set_track_number(audio ? muxer->audio : muxer->video);
  frame.set_timestamp(timestamp_ns);
  frame.set_is_key(key != 0);
  frame.set_discard_padding(discard_padding_ns);
  return muxer->segment.AddGenericFrame(&frame) ? 0 : -1;
}

int ggen_webm_muxer_finish(ggen_webm_muxer* muxer, double duration_ms) {
  muxer->segment.set_duration(duration_ms);
  return muxer->segment.Finalize() ? 0 : -1;
}

void ggen_webm_muxer_free(ggen_webm_muxer* muxer) { delete muxer; }

struct ggen_webm_info {
  int vp9;
  unsigned width;
  unsigned height;
  uint64_t default_duration_ns;
  int audio;
  unsigned channels;
  double sample_rate;
  const uint8_t* audio_private;
  size_t audio_private_size;
};

struct ggen_webm_demuxer {
  CallbackReader reader;
  mkvparser::Segment* segment;
  long long video;
  long long audio;
  const mkvparser::Cluster* cluster;
  const mkvparser::BlockEntry* entry;
  int frame;
  std::vector<uint8_t> buffer;
};

enum {
  GGEN_WEBM_INVALID = -1,
  GGEN_WEBM_NO_VIDEO = -2,
  GGEN_WEBM_VIDEO_CODEC = -3,
  GGEN_WEBM_AUDIO_CODEC = -4,
  GGEN_WEBM_NO_MEMORY = -5,
};

int ggen_webm_demuxer_new(ggen_read_fn read, void* context, uint64_t size, ggen_webm_info* info,
                          ggen_webm_demuxer** out) {
  ggen_webm_demuxer* demuxer = new (std::nothrow) ggen_webm_demuxer{
      CallbackReader(read, context, size), nullptr, 0, 0, nullptr, nullptr, 0, {}};
  if (!demuxer) return GGEN_WEBM_INVALID;
  long long position = 0;
  mkvparser::EBMLHeader header;
  if (header.Parse(&demuxer->reader, position) != 0 ||
      mkvparser::Segment::CreateInstance(&demuxer->reader, position, demuxer->segment) != 0 ||
      demuxer->segment->Load() < 0) {
    delete demuxer->segment;
    delete demuxer;
    return GGEN_WEBM_INVALID;
  }
  std::memset(info, 0, sizeof(*info));
  const mkvparser::Tracks* tracks = demuxer->segment->GetTracks();
  int status = 0;
  for (unsigned long i = 0; tracks && i < tracks->GetTracksCount(); ++i) {
    const mkvparser::Track* track = tracks->GetTrackByIndex(i);
    if (!track) continue;
    const char* codec = track->GetCodecId();
    codec = codec ? codec : "";
    if (track->GetType() == mkvparser::Track::kVideo && !demuxer->video) {
      if (std::strcmp(codec, "V_VP8") && std::strcmp(codec, "V_VP9")) {
        status = GGEN_WEBM_VIDEO_CODEC;
        break;
      }
      const mkvparser::VideoTrack* video = static_cast<const mkvparser::VideoTrack*>(track);
      demuxer->video = track->GetNumber();
      info->vp9 = std::strcmp(codec, "V_VP9") == 0;
      info->width = static_cast<unsigned>(video->GetWidth());
      info->height = static_cast<unsigned>(video->GetHeight());
      info->default_duration_ns = track->GetDefaultDuration();
    } else if (track->GetType() == mkvparser::Track::kAudio && !demuxer->audio) {
      if (std::strcmp(codec, "A_VORBIS")) {
        status = GGEN_WEBM_AUDIO_CODEC;
        break;
      }
      const mkvparser::AudioTrack* audio = static_cast<const mkvparser::AudioTrack*>(track);
      demuxer->audio = track->GetNumber();
      info->audio = 1;
      info->channels = static_cast<unsigned>(audio->GetChannels());
      info->sample_rate = audio->GetSamplingRate();
      info->audio_private = track->GetCodecPrivate(info->audio_private_size);
    }
  }
  if (status == 0 && !demuxer->video) status = GGEN_WEBM_NO_VIDEO;
  if (status != 0) {
    delete demuxer->segment;
    delete demuxer;
    return status;
  }
  demuxer->cluster = demuxer->segment->GetFirst();
  *out = demuxer;
  return 0;
}

int ggen_webm_demuxer_next(ggen_webm_demuxer* demuxer, int* audio, const uint8_t** data,
                           size_t* size, int64_t* timestamp_ns, int* key,
                           int64_t* discard_padding_ns) {
  for (;;) {
    const mkvparser::Cluster* cluster = demuxer->cluster;
    if (!cluster || cluster->EOS()) return 0;
    if (!demuxer->entry) {
      if (cluster->GetFirst(demuxer->entry) < 0) return -1;
      demuxer->frame = 0;
    } else {
      const mkvparser::Block* block = demuxer->entry->GetBlock();
      if (demuxer->frame >= block->GetFrameCount()) {
        if (cluster->GetNext(demuxer->entry, demuxer->entry) < 0) return -1;
        demuxer->frame = 0;
      }
    }
    if (!demuxer->entry || demuxer->entry->EOS()) {
      demuxer->cluster = demuxer->segment->GetNext(cluster);
      demuxer->entry = nullptr;
      continue;
    }
    const mkvparser::Block* block = demuxer->entry->GetBlock();
    long long track = block->GetTrackNumber();
    if ((track != demuxer->video && track != demuxer->audio) ||
        demuxer->frame >= block->GetFrameCount()) {
      demuxer->frame = block->GetFrameCount();
      continue;
    }
    const mkvparser::Block::Frame& frame = block->GetFrame(demuxer->frame++);
    if (frame.len < 0) return -1;
    try {
      demuxer->buffer.resize(static_cast<size_t>(frame.len));
    } catch (const std::bad_alloc&) {
      return GGEN_WEBM_NO_MEMORY;
    } catch (...) {
      return GGEN_WEBM_INVALID;
    }
    if (frame.len > 0 && frame.Read(&demuxer->reader, demuxer->buffer.data()) != 0) return -1;
    *audio = track == demuxer->audio;
    *data = demuxer->buffer.data();
    *size = demuxer->buffer.size();
    *timestamp_ns = block->GetTime(cluster);
    *key = block->IsKey();
    *discard_padding_ns = block->GetDiscardPadding();
    return 1;
  }
}

void ggen_webm_demuxer_free(ggen_webm_demuxer* demuxer) {
  delete demuxer->segment;
  delete demuxer;
}
}
