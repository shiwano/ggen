# frozen_string_literal: true

require "fileutils"
require "json"
require "securerandom"

class GGen
  # Where `save` moved each session file, and the file's identity there, so a resubmitted job's
  # outputs point to it.
  # @api private
  class Moves
    def initialize
      @lock = Mutex.new
      @moves = {}
    end

    def [](origin) = @lock.synchronize { @moves[origin] }

    def []=(origin, moved)
      @lock.synchronize { @moves[origin] = moved }
    end
  end

  # An output file. It is removed after `output_ttl` or at `close` unless saved.
  class Output
    attr_reader :name, :media_type, :size, :sha256

    def initialize(output, moves)
      @name = output[:name]
      @media_type = output[:mediaType]
      @size = output[:size]
      @sha256 = output[:sha256]
      @origin = output[:file]
      @moves = moves
    end

    # The absolute path of the file.
    def file
      moved = @moves[@origin]
      return @origin unless moved

      now = begin
        File.stat(moved[:path])
      rescue SystemCallError
        nil
      end
      if now && (now.dev != moved[:dev] || now.ino != moved[:ino])
        raise IOError, "#{moved[:path]} no longer holds #{name}; it was overwritten"
      end

      moved[:path]
    end

    # The bytes of the file, as a binary String.
    def read = File.binread(file)

    # Opens the file for reading; with a block, yields it and closes it.
    def open(&block)
      block ? File.open(file, "rb", &block) : File.open(file, "rb")
    end

    # Moves the file to `path`; `file` is `path` afterwards, also in a resubmitted job's result.
    def save(path)
      target = File.expand_path(path.to_s)
      FileUtils.mkdir_p(File.dirname(target))
      source = file
      identity = File.stat(source)
      begin
        File.rename(source, target)
        # Windows renames across drives by copying.
        identity = File.stat(target) if Gem.win_platform?
      rescue Errno::EXDEV
        copy = "#{target}.#{SecureRandom.uuid}.tmp"
        begin
          FileUtils.cp(source, copy)
          identity = File.stat(copy)
          File.rename(copy, target)
        ensure
          FileUtils.rm_f(copy)
        end
        FileUtils.rm_f(source)
      end
      @moves[@origin] = { path: target, dev: identity.dev, ino: identity.ino }
      target
    end
  end

  class Image < Output
    attr_reader :width, :height

    def initialize(output, moves)
      super
      @width = output[:width]
      @height = output[:height]
    end
  end

  class Audio < Output
    attr_reader :sample_rate, :channels

    def initialize(output, moves)
      super
      @sample_rate = output[:sampleRate]
      @channels = output[:channels]
    end
  end

  class Video < Output
    Track = Data.define(:sample_rate, :channels)

    # `count` is the number of frames; `audio` is the audio track, or nil.
    attr_reader :width, :height, :fps, :count, :audio

    def initialize(output, moves)
      super
      @width = output[:width]
      @height = output[:height]
      @fps = output[:fps]
      @count = output[:count]
      audio = output[:audio]
      @audio = audio && Track.new(sample_rate: audio[:sampleRate], channels: audio[:channels])
    end
  end

  class Transcript < Output
    # `start` and `end` are in seconds.
    Span = Data.define(:text, :start, :end, :speaker)
    # `language` is nil when no speech was heard.
    Content = Data.define(:text, :language, :spans)

    # The transcript the file holds.
    def read
      content = JSON.parse(File.read(file, encoding: "UTF-8"), symbolize_names: true)
      spans = content[:spans].map do |span|
        Span.new(text: span[:text], start: span[:start], end: span[:end], speaker: span[:speaker])
      end
      Content.new(text: content[:text], language: content[:language], spans: spans)
    end
  end

  class Beats < Output
    # Each beat's time in seconds from the start of the audio, in order; `downbeats` are the beats that start a bar.
    Content = Data.define(:beats, :downbeats)

    # The beats the file holds.
    def read
      content = JSON.parse(File.read(file, encoding: "UTF-8"), symbolize_names: true)
      Content.new(beats: content[:beats], downbeats: content[:downbeats])
    end
  end

  # Float32 values without a header, `channels` per pixel, row by row from the top left; for video, frame after frame,
  # with its `count` and `fps`.
  class Raster < Output
    attr_reader :width, :height, :channels, :dtype, :byte_order, :layout, :count, :fps

    def initialize(output, moves)
      super
      @width = output[:width]
      @height = output[:height]
      @channels = output[:channels]
      @dtype = output[:dtype]
      @byte_order = output[:byteOrder]
      @layout = output[:layout]
      @count = output[:count]
      @fps = output[:fps]
    end
  end

  class Intrinsics < Output
    # The 3×3 camera matrix in pixels, row by row, with the center of the top-left pixel at (0.5, 0.5).
    Content = Data.define(:matrix)

    # The intrinsics the file holds.
    def read
      content = JSON.parse(File.read(file, encoding: "UTF-8"), symbolize_names: true)
      Content.new(matrix: content[:matrix])
    end
  end

  class Embedding < Output
    # `vector` has unit length: the dot product of two vectors is their cosine similarity.
    Content = Data.define(:vector)

    # The embedding the file holds.
    def read
      content = JSON.parse(File.read(file, encoding: "UTF-8"), symbolize_names: true)
      Content.new(vector: content[:vector])
    end
  end

  class Detections < Output
    # An object found in an image: `box` is `{ x0:, y0:, x1:, y1: }`, the region [x0, x1) × [y0, y1); `label` is the
    # name of the object's class; `score` is from 0 to 1.
    Detection = Data.define(:box, :label, :score)
    # `detections` are the objects found, by descending score.
    Content = Data.define(:detections)

    # The detections the file holds.
    def read
      content = JSON.parse(File.read(file, encoding: "UTF-8"), symbolize_names: true)
      detections = content[:detections].map do |detection|
        Detection.new(box: detection[:box], label: detection[:label], score: detection[:score])
      end
      Content.new(detections: detections)
    end
  end

  class Shots < Output
    # The frames [start, end) of a video.
    Shot = Data.define(:start, :end)
    # `fps` is the frame rate of the video; `shots` are its shots, in order.
    Content = Data.define(:fps, :shots)

    # The shots the file holds.
    def read
      content = JSON.parse(File.read(file, encoding: "UTF-8"), symbolize_names: true)
      shots = content[:shots].map { |shot| Shot.new(start: shot[:start], end: shot[:end]) }
      Content.new(fps: content[:fps], shots: shots)
    end
  end

  class Tracks < Output
    # Where an object is in a 0-based frame of a video: `score` is from 0 to 1; `box` is `{ x0:, y0:, x1:, y1: }`, the
    # region [x0, x1) × [y0, y1).
    TrackedBox = Data.define(:frame, :score, :box)
    # An object followed through a video: `label` is the name of its class; `boxes` are by frame.
    ObjectTrack = Data.define(:id, :label, :boxes)
    # `fps` is the frame rate of the video; `tracks` are its objects, by `id`.
    Content = Data.define(:fps, :tracks)

    # The tracks the file holds.
    def read
      content = JSON.parse(File.read(file, encoding: "UTF-8"), symbolize_names: true)
      tracks = content[:tracks].map do |track|
        boxes = track[:boxes].map { |box| TrackedBox.new(frame: box[:frame], score: box[:score], box: box[:box]) }
        ObjectTrack.new(id: track[:id], label: track[:label], boxes: boxes)
      end
      Content.new(fps: content[:fps], tracks: tracks)
    end
  end

  class Poses < Output
    # A point of a body, in pixels from the top left of the image. At a `score` of 0 or below, it has no meaning.
    Keypoint = Data.define(:x, :y, :score)
    # A person in an image: `keypoints` are the 133 of COCO-WholeBody in its order.
    Pose = Data.define(:keypoints)
    # `poses` are the people, in the order of the boxes given.
    Content = Data.define(:poses)

    # The poses the file holds.
    def read
      content = JSON.parse(File.read(file, encoding: "UTF-8"), symbolize_names: true)
      poses = content[:poses].map do |pose|
        Pose.new(keypoints: pose[:keypoints].map { |k| Keypoint.new(x: k[:x], y: k[:y], score: k[:score]) })
      end
      Content.new(poses: poses)
    end
  end

  class Faces < Output
    # A point of a face, in pixels from the top left of the image.
    Landmark = Data.define(:x, :y)
    # A face found in an image: `box` is `{ x0:, y0:, x1:, y1: }`, the region [x0, x1) × [y0, y1); `landmarks` are,
    # in order, the subject's right eye, left eye, nose tip, right mouth corner and left mouth corner; `score` is
    # from 0 to 1.
    Face = Data.define(:box, :landmarks, :score)
    # `faces` are the faces found, by descending score.
    Content = Data.define(:faces)

    # The faces the file holds.
    def read
      content = JSON.parse(File.read(file, encoding: "UTF-8"), symbolize_names: true)
      faces = content[:faces].map do |face|
        Face.new(box: face[:box], landmarks: face[:landmarks].map { |l| Landmark.new(x: l[:x], y: l[:y]) },
                 score: face[:score])
      end
      Content.new(faces: faces)
    end
  end

  class Caption < Output
    # `text` says what the image or video shows, in English.
    Content = Data.define(:text)

    # The caption the file holds.
    def read
      content = JSON.parse(File.read(file, encoding: "UTF-8"), symbolize_names: true)
      Content.new(text: content[:text])
    end
  end

  class Classes < Output
    # How likely a class is: `score` is from 0 to 1, and those of all classes add up to 1.
    ClassScore = Data.define(:label, :score)
    # `classes` are every class of the model, by descending score.
    Content = Data.define(:classes)

    # The classes the file holds.
    def read
      content = JSON.parse(File.read(file, encoding: "UTF-8"), symbolize_names: true)
      classes = content[:classes].map { |c| ClassScore.new(label: c[:label], score: c[:score]) }
      Content.new(classes: classes)
    end
  end

  class Trajectories < Output
    # Where a point is in a frame, in pixels from the top left. Where it is not `visible`, its place is a guess.
    TrackedPoint = Data.define(:x, :y, :visible)
    # Where a point goes through a video: `positions` are one for each frame.
    Trajectory = Data.define(:positions)
    # `fps` is the frame rate of the video; `trajectories` are one for each point given, in its order.
    Content = Data.define(:fps, :trajectories)

    # The trajectories the file holds.
    def read
      content = JSON.parse(File.read(file, encoding: "UTF-8"), symbolize_names: true)
      trajectories = content[:trajectories].map do |trajectory|
        Trajectory.new(positions: trajectory[:positions].map do |point|
          TrackedPoint.new(x: point[:x], y: point[:y], visible: point[:visible])
        end)
      end
      Content.new(fps: content[:fps], trajectories: trajectories)
    end
  end

  class Cameras < Output
    # The camera that a frame was taken with: `intrinsics` is the 3×3 camera matrix in pixels, and `extrinsics` the
    # 3×4 matrix [R | t], with which the point p of the world is at R p + t from the camera. Both are row by row.
    Camera = Data.define(:intrinsics, :extrinsics)
    # `fps` is the frame rate of the video; `cameras` are one for each frame.
    Content = Data.define(:fps, :cameras)

    # The cameras the file holds.
    def read
      content = JSON.parse(File.read(file, encoding: "UTF-8"), symbolize_names: true)
      cameras = content[:cameras].map do |camera|
        Camera.new(intrinsics: camera[:intrinsics], extrinsics: camera[:extrinsics])
      end
      Content.new(fps: content[:fps], cameras: cameras)
    end
  end

  # Frames, each an `Image` in `items`.
  class Images
    include Enumerable

    attr_reader :name, :media_type, :count, :width, :height, :fps, :items

    def initialize(output, moves)
      @name = output[:name]
      @media_type = output[:mediaType]
      @count = output[:count]
      @width = output[:width]
      @height = output[:height]
      @fps = output[:fps]
      @items = output[:items].each_with_index.map do |item, index|
        Image.new(item.merge(name: "#{name}/#{index}", type: "image", mediaType: media_type,
                             width: width, height: height), moves)
      end
    end

    def each(&block)
      block ? @items.each(&block) : @items.each
    end
  end

  # The outputs of a job by name, and `request`, the request as run, with defaults and `seed` filled in.
  class Result
    include Enumerable

    attr_reader :request

    def initialize(outputs, request)
      @outputs = outputs
      @request = request
    end

    def [](name) = @outputs[name.to_sym]

    def fetch(name) = @outputs.fetch(name.to_sym)

    def key?(name) = @outputs.key?(name.to_sym)

    def keys = @outputs.keys

    def each(&block)
      block ? @outputs.each(&block) : @outputs.each
    end

    def to_h = @outputs.dup

    def deconstruct_keys(_keys) = to_h
  end

  OUTPUT_CLASSES = { "image" => Image, "images" => Images, "audio" => Audio, "video" => Video,
                     "transcript" => Transcript, "beats" => Beats, "raster" => Raster, "intrinsics" => Intrinsics,
                     "embedding" => Embedding, "detections" => Detections, "shots" => Shots, "tracks" => Tracks,
                     "poses" => Poses, "faces" => Faces, "caption" => Caption, "classes" => Classes,
                     "trajectories" => Trajectories, "cameras" => Cameras }.freeze
  private_constant :OUTPUT_CLASSES

  # @api private
  def self.to_output(output, moves) = OUTPUT_CLASSES.fetch(output[:type]).new(output, moves)
end
