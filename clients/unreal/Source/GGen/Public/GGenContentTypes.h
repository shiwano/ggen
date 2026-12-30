// Generated from openapi.json by Scripts/generate.py.
// clang-format off
#pragma once

#include "CoreMinimal.h"
#include "GGenContentTypes.generated.h"

/** The contents of a beats output. */
USTRUCT(BlueprintType)
struct GGEN_API FGGenBeats
{
	GENERATED_BODY()

	/** Each beat's time in seconds from the start of the audio, in order. */
	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	TArray<double> Beats;

	/** The beats that start a bar, in order. */
	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	TArray<double> Downbeats;
};

/** The camera that a frame of a video was taken with. */
USTRUCT(BlueprintType)
struct GGEN_API FGGenCamera
{
	GENERATED_BODY()

	/** The 3×3 camera matrix in pixels, row by row, with the center of the top-left pixel at (0.5, 0.5). 9 values. */
	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	TArray<double> Intrinsics;

	/** The 3×4 matrix [R | t], row by row: the point p of the world is at R p + t from the camera, X to the right, Y down and Z forward. 12 values. */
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

	/** The name of the class. */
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

	/** The name of the object's class, or the prompt that names it. */
	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	FString Label;

	/** From 0 to 1. */
	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	double Score = 0;
};

/** The contents of a detections output. */
USTRUCT(BlueprintType)
struct GGEN_API FGGenDetections
{
	GENERATED_BODY()

	/** The objects found, by descending score. */
	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	TArray<FGGenDetection> Detections;
};

/** The contents of an embedding output. */
USTRUCT(BlueprintType)
struct GGEN_API FGGenEmbedding
{
	GENERATED_BODY()

	/** Unit length: the dot product of two vectors is their cosine similarity. */
	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	TArray<double> Vector;
};

/** A point of a face. */
USTRUCT(BlueprintType)
struct GGEN_API FGGenLandmark
{
	GENERATED_BODY()

	/** In pixels from the left edge of the image, which it can lie outside of. */
	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	double X = 0;

	/** In pixels from the top edge of the image, which it can lie outside of. */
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

	/** The five of the face, in order: the subject's right eye, left eye, nose tip, right mouth corner and left mouth corner. */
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

	/** The faces found, by descending score. */
	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	TArray<FGGenFace> Faces;
};

/** The contents of an intrinsics output. */
USTRUCT(BlueprintType)
struct GGEN_API FGGenIntrinsics
{
	GENERATED_BODY()

	/** The 3×3 camera matrix in pixels, row by row, with the center of the top-left pixel at (0.5, 0.5). 9 values. */
	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	TArray<double> Matrix;
};

/** A point of a body. */
USTRUCT(BlueprintType)
struct GGEN_API FGGenKeypoint
{
	GENERATED_BODY()

	/** In pixels from the left edge of the image, which it can lie outside of. */
	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	double X = 0;

	/** In pixels from the top edge of the image, which it can lie outside of. */
	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	double Y = 0;

	/** How sure the model is of the point. At 0 or below, `x` and `y` have no meaning. */
	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	double Score = 0;
};

/** A person in an image. */
USTRUCT(BlueprintType)
struct GGEN_API FGGenPose
{
	GENERATED_BODY()

	/** The 133 keypoints of COCO-WholeBody in its order: 17 of the body from the nose down, 6 of the feet, 68 of the face, 21 of the left hand and 21 of the right. */
	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	TArray<FGGenKeypoint> Keypoints;
};

/** The contents of a poses output. */
USTRUCT(BlueprintType)
struct GGEN_API FGGenPoses
{
	GENERATED_BODY()

	/** The people, in the order of `boxes`. */
	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	TArray<FGGenPose> Poses;
};

/** The frames [start, end) of a video. */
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

	/** 0-based. */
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

	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	int32 Id = 0;

	/** The name of the object's class, or the prompt that names it. */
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

	/** The objects, by `id`. */
	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	TArray<FGGenObjectTrack> Tracks;
};

/** Where a point is in a frame of a video. */
USTRUCT(BlueprintType)
struct GGEN_API FGGenTrackedPoint
{
	GENERATED_BODY()

	/** In pixels from the left edge of the frame, which it can lie outside of. */
	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	double X = 0;

	/** In pixels from the top edge of the frame, which it can lie outside of. */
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

	/** One for each of `points`, in its order. */
	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	TArray<FGGenTrajectory> Trajectories;
};

/** A part of a transcript: a word, a character, a tokenizer piece or a speaker's turn. */
USTRUCT(BlueprintType)
struct GGEN_API FGGenTranscriptSpan
{
	GENERATED_BODY()

	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	FString Text;

	/** Seconds from the start of the audio. */
	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	double Start = 0;

	/** Seconds from the start of the audio. */
	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	double End = 0;

	/** The speaker's label, null when the family does not tell speakers apart. */
	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	FString Speaker;
};

/** The contents of a transcript output. */
USTRUCT(BlueprintType)
struct GGEN_API FGGenTranscript
{
	GENERATED_BODY()

	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	FString Text;

	/** The language's code, null when no speech was heard or the family did not identify it. */
	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	FString Language;

	/** The transcript's parts in order, each a word, a character, a tokenizer piece or a speaker's turn by the family and the language. */
	UPROPERTY(BlueprintReadOnly, Category = "GGen")
	TArray<FGGenTranscriptSpan> Spans;
};
