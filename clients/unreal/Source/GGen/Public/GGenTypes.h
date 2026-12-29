#pragma once

#include "CoreMinimal.h"
#include "GGenTypes.generated.h"

struct FGGenOutputHandle;
struct FGGenStop;

DECLARE_LOG_CATEGORY_EXTERN(LogGGen, Log, All);

/** Every failure of the plugin. Code is the server's ErrorCode,
 * BINARY_UNAVAILABLE, PROCESS_EXITED or CANCELLED. */
USTRUCT(BlueprintType)
struct GGEN_API FGGenError
{
	GENERATED_BODY()

	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	FString Code;

	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	FString Message;

	/** The request key the error is about, such as inputs.width. */
	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	FString Field;

	/** The log of a failed job, one "<level>: <message>" per record. */
	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	TArray<FString> Log;

	/** The end of the child's stderr, for PROCESS_EXITED and a failed start. */
	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	FString Stderr;
};

/**
 * The status of a job. QueuePosition is set while queued, else -1. Fraction is
 * the progress of Status from 0 to 1, or -1 while unknown.
 */
USTRUCT(BlueprintType)
struct GGEN_API FGGenProgress
{
	GENERATED_BODY()

	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	FString Status;

	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	int32 QueuePosition = -1;

	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	double Fraction = -1;
};

/** The download of the binary of Backend while a session opens, in bytes. */
USTRUCT(BlueprintType)
struct GGEN_API FGGenDownloadProgress
{
	GENERATED_BODY()

	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	FString Backend;

	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	int64 Completed = 0;

	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	int64 Total = 0;
};

/**
 * How a session runs ggen. ModelDirs default to the binary's default. The
 * binaries go to BinaryDir/<version>, BinaryDir defaulting to the cache;
 * without bPruneBinaries, the other versions' directories in BinaryDir stay
 * after downloading a binary. An empty Backend, or auto, runs the first of
 * cuda, rocm, vulkan and cpu with a device; Metal on macOS. Device -1 is the
 * backend's default. Without bDownload, neither the binary nor weights are
 * downloaded. Engine "fake" runs jobs without an engine or weights. HfToken is
 * passed to ggen as HF_TOKEN, and CivitaiToken as CIVITAI_TOKEN. Url and
 * ApiKey name a ggen serve to relay jobs to. OutputTtl is the seconds a
 * finished job and its unsaved outputs last; 0 is the default, 3600.
 */
USTRUCT(BlueprintType)
struct GGEN_API FGGenOptions
{
	GENERATED_BODY()

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "GGen")
	TArray<FString> ModelDirs;

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "GGen")
	FString BinaryDir;

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "GGen")
	bool bPruneBinaries = true;

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "GGen")
	FString Backend;

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "GGen")
	int32 Device = -1;

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "GGen")
	bool bDownload = true;

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "GGen")
	FString Engine;

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "GGen")
	FString HfToken;

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "GGen")
	FString CivitaiToken;

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "GGen")
	FString Url;

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "GGen")
	FString ApiKey;

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "GGen")
	int32 OutputTtl = 0;
};

/**
 * A job. Inputs, Params, Formats and Components are JSON objects with the keys
 * of the request JSON, empty for none. A media input is a file path. Id is the
 * job ID, a random UUID when empty.
 */
USTRUCT(BlueprintType)
struct GGEN_API FGGenRequest
{
	GENERATED_BODY()

	FGGenRequest() = default;
	explicit FGGenRequest(FString InKind, FString InInputs = FString(), FString InParams = FString())
	    : Kind(MoveTemp(InKind)), Inputs(MoveTemp(InInputs)), Params(MoveTemp(InParams))
	{
	}

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "GGen")
	FString Kind;

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "GGen")
	FString Inputs;

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "GGen")
	FString Params;

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "GGen")
	FString Formats;

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "GGen")
	FString Components;

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "GGen")
	FString Id;
};

/**
 * A part of a transcript: a word, a character, a tokenizer piece or a
 * speaker's turn by the family and the language. Start and End are seconds
 * from the start of the audio. Speaker is empty when the family does not tell
 * speakers apart.
 */
USTRUCT(BlueprintType)
struct GGEN_API FGGenTranscriptSpan
{
	GENERATED_BODY()

	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	FString Text;

	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	double Start = 0;

	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	double End = 0;

	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	FString Speaker;
};

/** The contents of a transcript output. Language is empty when no speech was heard. */
USTRUCT(BlueprintType)
struct GGEN_API FGGenTranscript
{
	GENERATED_BODY()

	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	FString Text;

	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	FString Language;

	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	TArray<FGGenTranscriptSpan> Spans;
};

/**
 * The contents of a beats output: each beat's time in seconds from the start
 * of the audio, and the beats that start a bar, in order.
 */
USTRUCT(BlueprintType)
struct GGEN_API FGGenBeats
{
	GENERATED_BODY()

	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	TArray<double> Beats;

	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	TArray<double> Downbeats;
};

/**
 * The contents of an intrinsics output: the 3×3 camera matrix in pixels, row
 * by row, with the center of the top-left pixel at (0.5, 0.5).
 */
USTRUCT(BlueprintType)
struct GGEN_API FGGenIntrinsics
{
	GENERATED_BODY()

	/** 9 values. */
	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	TArray<double> Matrix;
};

/**
 * The contents of an embedding output: a unit vector, so the dot product of
 * two is their cosine similarity.
 */
USTRUCT(BlueprintType)
struct GGEN_API FGGenEmbedding
{
	GENERATED_BODY()

	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	TArray<double> Vector;
};

/** The region [X0, X1) × [Y0, Y1) in an image, in pixels. */
USTRUCT(BlueprintType)
struct GGEN_API FGGenBox
{
	GENERATED_BODY()

	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	int32 X0 = 0;

	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	int32 Y0 = 0;

	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	int32 X1 = 0;

	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	int32 Y1 = 0;
};

/** An object found in an image. */
USTRUCT(BlueprintType)
struct GGEN_API FGGenDetection
{
	GENERATED_BODY()

	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	FGGenBox Box;

	/** The name of the object's class. */
	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	FString Label;

	/** From 0 to 1. */
	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	double Score = 0;
};

/** The contents of a detections output, by descending score. */
USTRUCT(BlueprintType)
struct GGEN_API FGGenDetections
{
	GENERATED_BODY()

	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	TArray<FGGenDetection> Detections;
};

/** The frames [Start, End) of a video. */
USTRUCT(BlueprintType)
struct GGEN_API FGGenShot
{
	GENERATED_BODY()

	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	int32 Start = 0;

	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	int32 End = 0;
};

/** The contents of a shots output. */
USTRUCT(BlueprintType)
struct GGEN_API FGGenShots
{
	GENERATED_BODY()

	/** The frame rate of the video. */
	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	double Fps = 0;

	/** The shots, in order. */
	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	TArray<FGGenShot> Shots;
};

/** Where an object is in a frame of a video. */
USTRUCT(BlueprintType)
struct GGEN_API FGGenTrackedBox
{
	GENERATED_BODY()

	/** The 0-based frame. */
	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	int32 Frame = 0;

	/** From 0 to 1. */
	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	double Score = 0;

	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	FGGenBox Box;
};

/** An object followed through a video. */
USTRUCT(BlueprintType)
struct GGEN_API FGGenObjectTrack
{
	GENERATED_BODY()

	/** The number of the object, from 1. */
	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	int32 Id = 0;

	/** The name of the object's class. */
	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	FString Label;

	/** Where the object is, by frame. */
	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	TArray<FGGenTrackedBox> Boxes;
};

/** The contents of a tracks output. */
USTRUCT(BlueprintType)
struct GGEN_API FGGenTracks
{
	GENERATED_BODY()

	/** The frame rate of the video. */
	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	double Fps = 0;

	/** The objects, by Id. */
	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	TArray<FGGenObjectTrack> Tracks;
};

/** A point of a body, in pixels from the top left of the image. */
USTRUCT(BlueprintType)
struct GGEN_API FGGenKeypoint
{
	GENERATED_BODY()

	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	double X = 0;

	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	double Y = 0;

	/** At 0 or below, X and Y have no meaning. */
	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	double Score = 0;
};

/** A person in an image. */
USTRUCT(BlueprintType)
struct GGEN_API FGGenPose
{
	GENERATED_BODY()

	/** The 133 keypoints of COCO-WholeBody in its order. */
	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	TArray<FGGenKeypoint> Keypoints;
};

/** The contents of a poses output. */
USTRUCT(BlueprintType)
struct GGEN_API FGGenPoses
{
	GENERATED_BODY()

	/** The people, in the order of the boxes given. */
	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	TArray<FGGenPose> Poses;
};

/** A point of a face, in pixels from the top left of the image. */
USTRUCT(BlueprintType)
struct GGEN_API FGGenLandmark
{
	GENERATED_BODY()

	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	double X = 0;

	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	double Y = 0;
};

/** A face found in an image. */
USTRUCT(BlueprintType)
struct GGEN_API FGGenFace
{
	GENERATED_BODY()

	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	FGGenBox Box;

	/** In order, the subject's right eye, left eye, nose tip, right mouth corner and left mouth corner. */
	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	TArray<FGGenLandmark> Landmarks;

	/** From 0 to 1. */
	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	double Score = 0;
};

/** The contents of a faces output. */
USTRUCT(BlueprintType)
struct GGEN_API FGGenFaces
{
	GENERATED_BODY()

	/** By descending score. */
	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	TArray<FGGenFace> Faces;
};

/** The contents of a caption output. */
USTRUCT(BlueprintType)
struct GGEN_API FGGenCaption
{
	GENERATED_BODY()

	/** What the image or video shows, in English. */
	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	FString Text;
};

/** How likely a class is. */
USTRUCT(BlueprintType)
struct GGEN_API FGGenClassScore
{
	GENERATED_BODY()

	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	FString Label;

	/** From 0 to 1. Those of all classes add up to 1. */
	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	double Score = 0;
};

/** The contents of a classes output. */
USTRUCT(BlueprintType)
struct GGEN_API FGGenClasses
{
	GENERATED_BODY()

	/** Every class of the model, by descending score. */
	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	TArray<FGGenClassScore> Classes;
};

/** Where a point is in a frame of a video, in pixels from the top left. */
USTRUCT(BlueprintType)
struct GGEN_API FGGenTrackedPoint
{
	GENERATED_BODY()

	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	double X = 0;

	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	double Y = 0;

	/** Whether the point is in sight. Where it is not, its place is a guess. */
	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	bool bVisible = false;
};

/** Where a point goes through a video. */
USTRUCT(BlueprintType)
struct GGEN_API FGGenTrajectory
{
	GENERATED_BODY()

	/** One for each frame. */
	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	TArray<FGGenTrackedPoint> Positions;
};

/** The contents of a trajectories output. */
USTRUCT(BlueprintType)
struct GGEN_API FGGenTrajectories
{
	GENERATED_BODY()

	/** The frame rate of the video. */
	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	double Fps = 0;

	/** One for each point given, in its order. */
	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	TArray<FGGenTrajectory> Trajectories;
};

/** The camera that a frame of a video was taken with. */
USTRUCT(BlueprintType)
struct GGEN_API FGGenCamera
{
	GENERATED_BODY()

	/** The 9 values of the 3×3 camera matrix in pixels, row by row. */
	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	TArray<double> Intrinsics;

	/** The 12 values of the 3×4 matrix [R | t], row by row: the point p of the world is at R p + t from the camera, X to the right, Y down and Z forward. */
	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	TArray<double> Extrinsics;
};

/** The contents of a cameras output. */
USTRUCT(BlueprintType)
struct GGEN_API FGGenCameras
{
	GENERATED_BODY()

	/** The frame rate of the video. */
	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	double Fps = 0;

	/** One for each frame. */
	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	TArray<FGGenCamera> Cameras;
};

/**
 * An output of a job. Path is its file, removed when the session closes unless
 * saved. Images holds the frames of an images output. Fields an output lacks
 * are 0.
 */
USTRUCT(BlueprintType)
struct GGEN_API FGGenOutput
{
	GENERATED_BODY()

	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	FString Name;

	/** image, images, audio, video, transcript, beats, raster, intrinsics, embedding, detections, shots, tracks, poses, faces, caption, classes, trajectories or cameras. */
	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	FString Type;

	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	FString MediaType;

	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	FString Path;

	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	int64 Size = 0;

	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	FString Sha256;

	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	int32 Width = 0;

	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	int32 Height = 0;

	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	double Fps = 0;

	/** The number of frames of a video or images output, or of the raster of a video. */
	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	int32 Count = 0;

	/** Of an audio output, or of a video's audio track; 0 for a video without one. */
	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	int32 SampleRate = 0;

	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	int32 Channels = 0;

	/**
	 * Of a raster output, float32 values without a header, Channels per pixel,
	 * row by row from the top left; for video, frame after frame: float32, little and hwc.
	 */
	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	FString Dtype;

	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	FString ByteOrder;

	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	FString Layout;

	/** The files of the frames of an images output. */
	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	TArray<FString> Images;

	TSharedPtr<FGGenOutputHandle> Handle;
};

/** The outputs of a job by name, and Request, the request as run as JSON, with
 * defaults and seed filled in. */
USTRUCT(BlueprintType)
struct GGEN_API FGGenResult
{
	GENERATED_BODY()

	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	TMap<FString, FGGenOutput> Outputs;

	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	FString Request;

	/** The first output of the type, or null. */
	const FGGenOutput* FindByType(const FString& Type) const;
};

/**
 * What to ship with a game. Models are kinds whose default weights go to
 * ModelDir; Platform is linux-x86_64, linux-arm64, windows-x86_64 or
 * darwin-arm64, defaulting to this machine's; the binaries of Backends go to
 * BinaryDir/<version>. BinaryDir and ModelDir default to the project's
 * GGen/bin and GGen/models. bVerify computes the SHA-256 of each weight
 * already in ModelDir instead of trusting its record.
 */
USTRUCT(BlueprintType)
struct GGEN_API FGGenBundleOptions
{
	GENERATED_BODY()

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "GGen")
	TArray<FString> Models;

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "GGen")
	FString Platform;

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "GGen")
	TArray<FString> Backends;

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "GGen")
	FString BinaryDir;

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "GGen")
	FString ModelDir;

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "GGen")
	FString HfToken;

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "GGen")
	FString CivitaiToken;

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "GGen")
	bool bVerify = false;
};

/** Cancels the job or the open that returned it. Does nothing once it ended. */
class GGEN_API FGGenCancellation
{
public:
	FGGenCancellation() = default;
	explicit FGGenCancellation(TSharedPtr<FGGenStop> InStop) : Stop(MoveTemp(InStop)) {}

	void Cancel() const;

private:
	TSharedPtr<FGGenStop> Stop;
};
