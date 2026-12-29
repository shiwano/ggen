#pragma once

#include "CoreMinimal.h"
#include "GGenTypes.h"
#include "Kismet/BlueprintFunctionLibrary.h"
#include "GGenOutputs.generated.h"

class UFileMediaSource;
class USoundWave;
class UTexture2D;

/** Converts outputs to engine assets. Call them on the game thread. */
UCLASS()
class GGEN_API UGGenOutputs : public UBlueprintFunctionLibrary
{
	GENERATED_BODY()

public:
	/** A new transient texture with the image, or null with Error set. */
	UFUNCTION(BlueprintCallable, Category = "GGen")
	static UTexture2D* ToTexture2D(const FGGenOutput& Image, FGGenError& Error);

	/** A new texture per frame of an images output, or empty with Error set. */
	UFUNCTION(BlueprintCallable, Category = "GGen")
	static TArray<UTexture2D*> ToTexture2DArray(const FGGenOutput& Images, FGGenError& Error);

	/** A new sound wave with the audio, a 16-bit PCM WAV, or null with Error set. */
	UFUNCTION(BlueprintCallable, Category = "GGen")
	static USoundWave* ToSoundWave(const FGGenOutput& Audio, FGGenError& Error);

	/**
	 * A media source that plays the video, a WebM file, with a player that decodes VP8 and Vorbis, or null with Error
	 * set.
	 */
	UFUNCTION(BlueprintCallable, Category = "GGen")
	static UFileMediaSource* ToMediaSource(const FGGenOutput& Video, FGGenError& Error);

	/** The transcript a transcript output holds, or empty with Error set. */
	UFUNCTION(BlueprintCallable, Category = "GGen")
	static FGGenTranscript ToTranscript(const FGGenOutput& Transcript, FGGenError& Error);

	/** The beats a beats output holds, or empty with Error set. */
	UFUNCTION(BlueprintCallable, Category = "GGen")
	static FGGenBeats ToBeats(const FGGenOutput& Beats, FGGenError& Error);

	/** The camera matrix an intrinsics output holds, or empty with Error set. */
	UFUNCTION(BlueprintCallable, Category = "GGen")
	static FGGenIntrinsics ToIntrinsics(const FGGenOutput& Intrinsics, FGGenError& Error);

	/** The vector an embedding output holds, or empty with Error set. */
	UFUNCTION(BlueprintCallable, Category = "GGen")
	static FGGenEmbedding ToEmbedding(const FGGenOutput& Embedding, FGGenError& Error);

	/** The objects a detections output holds, or empty with Error set. */
	UFUNCTION(BlueprintCallable, Category = "GGen")
	static FGGenDetections ToDetections(const FGGenOutput& Detections, FGGenError& Error);

	/** The shots a shots output holds, or empty with Error set. */
	UFUNCTION(BlueprintCallable, Category = "GGen")
	static FGGenShots ToShots(const FGGenOutput& Shots, FGGenError& Error);

	/** The tracks a tracks output holds, or empty with Error set. */
	UFUNCTION(BlueprintCallable, Category = "GGen")
	static FGGenTracks ToTracks(const FGGenOutput& Tracks, FGGenError& Error);

	/** The poses a poses output holds, or empty with Error set. */
	UFUNCTION(BlueprintCallable, Category = "GGen")
	static FGGenPoses ToPoses(const FGGenOutput& Poses, FGGenError& Error);

	/** The faces a faces output holds, or empty with Error set. */
	UFUNCTION(BlueprintCallable, Category = "GGen")
	static FGGenFaces ToFaces(const FGGenOutput& Faces, FGGenError& Error);

	/** The caption a caption output holds, or empty with Error set. */
	UFUNCTION(BlueprintCallable, Category = "GGen")
	static FGGenCaption ToCaption(const FGGenOutput& Caption, FGGenError& Error);

	/** The classes a classes output holds, or empty with Error set. */
	UFUNCTION(BlueprintCallable, Category = "GGen")
	static FGGenClasses ToClasses(const FGGenOutput& Classes, FGGenError& Error);

	/** The trajectories a trajectories output holds, or empty with Error set. */
	UFUNCTION(BlueprintCallable, Category = "GGen")
	static FGGenTrajectories ToTrajectories(const FGGenOutput& Trajectories, FGGenError& Error);

	/** The cameras a cameras output holds, or empty with Error set. */
	UFUNCTION(BlueprintCallable, Category = "GGen")
	static FGGenCameras ToCameras(const FGGenOutput& Cameras, FGGenError& Error);

	/**
	 * Moves the file of the output to Path, copying it across file systems, and sets the output's Path to it. False
	 * with Error set on a failure.
	 */
	UFUNCTION(BlueprintCallable, Category = "GGen")
	static bool Save(UPARAM(ref) FGGenOutput& Output, const FString& Path, FGGenError& Error);
};
