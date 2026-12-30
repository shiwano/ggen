// Generated from openapi.json by Scripts/generate.py.
// clang-format off
#pragma once

#include "CoreMinimal.h"
#include "GGenTypes.h"
#include "Kismet/BlueprintFunctionLibrary.h"
#include "GGenContents.generated.h"

/** Reads the outputs that are JSON. */
UCLASS()
class GGEN_API UGGenContents : public UBlueprintFunctionLibrary
{
	GENERATED_BODY()

public:
	/** The contents of a beats output, or empty with Error set. */
	UFUNCTION(BlueprintCallable, Category = "GGen")
	static FGGenBeats ToBeats(const FGGenOutput& Beats, FGGenError& Error);

	/** The contents of a cameras output, or empty with Error set. */
	UFUNCTION(BlueprintCallable, Category = "GGen")
	static FGGenCameras ToCameras(const FGGenOutput& Cameras, FGGenError& Error);

	/** The contents of a caption output, or empty with Error set. */
	UFUNCTION(BlueprintCallable, Category = "GGen")
	static FGGenCaption ToCaption(const FGGenOutput& Caption, FGGenError& Error);

	/** The contents of a classes output, or empty with Error set. */
	UFUNCTION(BlueprintCallable, Category = "GGen")
	static FGGenClasses ToClasses(const FGGenOutput& Classes, FGGenError& Error);

	/** The contents of a detections output, or empty with Error set. */
	UFUNCTION(BlueprintCallable, Category = "GGen")
	static FGGenDetections ToDetections(const FGGenOutput& Detections, FGGenError& Error);

	/** The contents of an embedding output, or empty with Error set. */
	UFUNCTION(BlueprintCallable, Category = "GGen")
	static FGGenEmbedding ToEmbedding(const FGGenOutput& Embedding, FGGenError& Error);

	/** The contents of a faces output, or empty with Error set. */
	UFUNCTION(BlueprintCallable, Category = "GGen")
	static FGGenFaces ToFaces(const FGGenOutput& Faces, FGGenError& Error);

	/** The contents of an intrinsics output, or empty with Error set. */
	UFUNCTION(BlueprintCallable, Category = "GGen")
	static FGGenIntrinsics ToIntrinsics(const FGGenOutput& Intrinsics, FGGenError& Error);

	/** The contents of a poses output, or empty with Error set. */
	UFUNCTION(BlueprintCallable, Category = "GGen")
	static FGGenPoses ToPoses(const FGGenOutput& Poses, FGGenError& Error);

	/** The contents of a shots output, or empty with Error set. */
	UFUNCTION(BlueprintCallable, Category = "GGen")
	static FGGenShots ToShots(const FGGenOutput& Shots, FGGenError& Error);

	/** The contents of a tracks output, or empty with Error set. */
	UFUNCTION(BlueprintCallable, Category = "GGen")
	static FGGenTracks ToTracks(const FGGenOutput& Tracks, FGGenError& Error);

	/** The contents of a trajectories output, or empty with Error set. */
	UFUNCTION(BlueprintCallable, Category = "GGen")
	static FGGenTrajectories ToTrajectories(const FGGenOutput& Trajectories, FGGenError& Error);

	/** The contents of a transcript output, or empty with Error set. */
	UFUNCTION(BlueprintCallable, Category = "GGen")
	static FGGenTranscript ToTranscript(const FGGenOutput& Transcript, FGGenError& Error);
};
