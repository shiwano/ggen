// Generated from openapi.json by Scripts/generate.py.
// clang-format off
#pragma once

#include "CoreMinimal.h"
#include "GGenRunAction.h"
#include "GGenTypes.h"
#include "GGenContentActions.generated.h"

DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FGGenBeatsPin, const FGGenBeats&, Beats, const FGGenOutput&, Output);
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FGGenCamerasPin, const FGGenCameras&, Cameras, const FGGenOutput&, Output);
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FGGenCaptionPin, const FGGenCaption&, Caption, const FGGenOutput&, Output);
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FGGenClassesPin, const FGGenClasses&, Classes, const FGGenOutput&, Output);
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FGGenDetectionsPin, const FGGenDetections&, Detections, const FGGenOutput&, Output);
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FGGenEmbeddingPin, const FGGenEmbedding&, Embedding, const FGGenOutput&, Output);
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FGGenFacesPin, const FGGenFaces&, Faces, const FGGenOutput&, Output);
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FGGenIntrinsicsPin, const FGGenIntrinsics&, Intrinsics, const FGGenOutput&, Output);
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FGGenPosesPin, const FGGenPoses&, Poses, const FGGenOutput&, Output);
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FGGenShotsPin, const FGGenShots&, Shots, const FGGenOutput&, Output);
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FGGenTracksPin, const FGGenTracks&, Tracks, const FGGenOutput&, Output);
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FGGenTrajectoriesPin, const FGGenTrajectories&, Trajectories, const FGGenOutput&, Output);
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FGGenTranscriptPin, const FGGenTranscript&, Transcript, const FGGenOutput&, Output);

UCLASS()
class GGEN_API UGGenRunBeatsAction : public UGGenRunAction
{
	GENERATED_BODY()

public:
	UPROPERTY(BlueprintAssignable)
	FGGenBeatsPin OnSucceeded;

	/** Runs a job and reads its beats output. */
	UFUNCTION(BlueprintCallable, meta = (BlueprintInternalUseOnly = "true", AdvancedDisplay = "Formats", DisplayName = "GGen Run Beats"), Category = "GGen")
	static UGGenRunBeatsAction* RunBeats(UGGenSession* Session, const FString& Kind, const FString& Inputs, const FString& Formats);

protected:
	virtual void Succeed(const FGGenOutput& Output) override;
};

UCLASS()
class GGEN_API UGGenRunCamerasAction : public UGGenRunAction
{
	GENERATED_BODY()

public:
	UPROPERTY(BlueprintAssignable)
	FGGenCamerasPin OnSucceeded;

	/** Runs a job and reads its cameras output. */
	UFUNCTION(BlueprintCallable, meta = (BlueprintInternalUseOnly = "true", AdvancedDisplay = "Formats", DisplayName = "GGen Run Cameras"), Category = "GGen")
	static UGGenRunCamerasAction* RunCameras(UGGenSession* Session, const FString& Kind, const FString& Inputs, const FString& Formats);

protected:
	virtual void Succeed(const FGGenOutput& Output) override;
};

UCLASS()
class GGEN_API UGGenRunCaptionAction : public UGGenRunAction
{
	GENERATED_BODY()

public:
	UPROPERTY(BlueprintAssignable)
	FGGenCaptionPin OnSucceeded;

	/** Runs a job and reads its caption output. */
	UFUNCTION(BlueprintCallable, meta = (BlueprintInternalUseOnly = "true", AdvancedDisplay = "Formats", DisplayName = "GGen Run Caption"), Category = "GGen")
	static UGGenRunCaptionAction* RunCaption(UGGenSession* Session, const FString& Kind, const FString& Inputs, const FString& Formats);

protected:
	virtual void Succeed(const FGGenOutput& Output) override;
};

UCLASS()
class GGEN_API UGGenRunClassesAction : public UGGenRunAction
{
	GENERATED_BODY()

public:
	UPROPERTY(BlueprintAssignable)
	FGGenClassesPin OnSucceeded;

	/** Runs a job and reads its classes output. */
	UFUNCTION(BlueprintCallable, meta = (BlueprintInternalUseOnly = "true", AdvancedDisplay = "Formats", DisplayName = "GGen Run Classes"), Category = "GGen")
	static UGGenRunClassesAction* RunClasses(UGGenSession* Session, const FString& Kind, const FString& Inputs, const FString& Formats);

protected:
	virtual void Succeed(const FGGenOutput& Output) override;
};

UCLASS()
class GGEN_API UGGenRunDetectionsAction : public UGGenRunAction
{
	GENERATED_BODY()

public:
	UPROPERTY(BlueprintAssignable)
	FGGenDetectionsPin OnSucceeded;

	/** Runs a job and reads its detections output. */
	UFUNCTION(BlueprintCallable, meta = (BlueprintInternalUseOnly = "true", AdvancedDisplay = "Formats", DisplayName = "GGen Run Detections"), Category = "GGen")
	static UGGenRunDetectionsAction* RunDetections(UGGenSession* Session, const FString& Kind, const FString& Inputs, const FString& Formats);

protected:
	virtual void Succeed(const FGGenOutput& Output) override;
};

UCLASS()
class GGEN_API UGGenRunEmbeddingAction : public UGGenRunAction
{
	GENERATED_BODY()

public:
	UPROPERTY(BlueprintAssignable)
	FGGenEmbeddingPin OnSucceeded;

	/** Runs a job and reads its embedding output. */
	UFUNCTION(BlueprintCallable, meta = (BlueprintInternalUseOnly = "true", AdvancedDisplay = "Formats", DisplayName = "GGen Run Embedding"), Category = "GGen")
	static UGGenRunEmbeddingAction* RunEmbedding(UGGenSession* Session, const FString& Kind, const FString& Inputs, const FString& Formats);

protected:
	virtual void Succeed(const FGGenOutput& Output) override;
};

UCLASS()
class GGEN_API UGGenRunFacesAction : public UGGenRunAction
{
	GENERATED_BODY()

public:
	UPROPERTY(BlueprintAssignable)
	FGGenFacesPin OnSucceeded;

	/** Runs a job and reads its faces output. */
	UFUNCTION(BlueprintCallable, meta = (BlueprintInternalUseOnly = "true", AdvancedDisplay = "Formats", DisplayName = "GGen Run Faces"), Category = "GGen")
	static UGGenRunFacesAction* RunFaces(UGGenSession* Session, const FString& Kind, const FString& Inputs, const FString& Formats);

protected:
	virtual void Succeed(const FGGenOutput& Output) override;
};

UCLASS()
class GGEN_API UGGenRunIntrinsicsAction : public UGGenRunAction
{
	GENERATED_BODY()

public:
	UPROPERTY(BlueprintAssignable)
	FGGenIntrinsicsPin OnSucceeded;

	/** Runs a job and reads its intrinsics output. */
	UFUNCTION(BlueprintCallable, meta = (BlueprintInternalUseOnly = "true", AdvancedDisplay = "Formats", DisplayName = "GGen Run Intrinsics"), Category = "GGen")
	static UGGenRunIntrinsicsAction* RunIntrinsics(UGGenSession* Session, const FString& Kind, const FString& Inputs, const FString& Formats);

protected:
	virtual void Succeed(const FGGenOutput& Output) override;
};

UCLASS()
class GGEN_API UGGenRunPosesAction : public UGGenRunAction
{
	GENERATED_BODY()

public:
	UPROPERTY(BlueprintAssignable)
	FGGenPosesPin OnSucceeded;

	/** Runs a job and reads its poses output. */
	UFUNCTION(BlueprintCallable, meta = (BlueprintInternalUseOnly = "true", AdvancedDisplay = "Formats", DisplayName = "GGen Run Poses"), Category = "GGen")
	static UGGenRunPosesAction* RunPoses(UGGenSession* Session, const FString& Kind, const FString& Inputs, const FString& Formats);

protected:
	virtual void Succeed(const FGGenOutput& Output) override;
};

UCLASS()
class GGEN_API UGGenRunShotsAction : public UGGenRunAction
{
	GENERATED_BODY()

public:
	UPROPERTY(BlueprintAssignable)
	FGGenShotsPin OnSucceeded;

	/** Runs a job and reads its shots output. */
	UFUNCTION(BlueprintCallable, meta = (BlueprintInternalUseOnly = "true", AdvancedDisplay = "Formats", DisplayName = "GGen Run Shots"), Category = "GGen")
	static UGGenRunShotsAction* RunShots(UGGenSession* Session, const FString& Kind, const FString& Inputs, const FString& Formats);

protected:
	virtual void Succeed(const FGGenOutput& Output) override;
};

UCLASS()
class GGEN_API UGGenRunTracksAction : public UGGenRunAction
{
	GENERATED_BODY()

public:
	UPROPERTY(BlueprintAssignable)
	FGGenTracksPin OnSucceeded;

	/** Runs a job and reads its tracks output. */
	UFUNCTION(BlueprintCallable, meta = (BlueprintInternalUseOnly = "true", AdvancedDisplay = "Formats", DisplayName = "GGen Run Tracks"), Category = "GGen")
	static UGGenRunTracksAction* RunTracks(UGGenSession* Session, const FString& Kind, const FString& Inputs, const FString& Formats);

protected:
	virtual void Succeed(const FGGenOutput& Output) override;
};

UCLASS()
class GGEN_API UGGenRunTrajectoriesAction : public UGGenRunAction
{
	GENERATED_BODY()

public:
	UPROPERTY(BlueprintAssignable)
	FGGenTrajectoriesPin OnSucceeded;

	/** Runs a job and reads its trajectories output. */
	UFUNCTION(BlueprintCallable, meta = (BlueprintInternalUseOnly = "true", AdvancedDisplay = "Formats", DisplayName = "GGen Run Trajectories"), Category = "GGen")
	static UGGenRunTrajectoriesAction* RunTrajectories(UGGenSession* Session, const FString& Kind, const FString& Inputs, const FString& Formats);

protected:
	virtual void Succeed(const FGGenOutput& Output) override;
};

UCLASS()
class GGEN_API UGGenRunTranscriptAction : public UGGenRunAction
{
	GENERATED_BODY()

public:
	UPROPERTY(BlueprintAssignable)
	FGGenTranscriptPin OnSucceeded;

	/** Runs a job and reads its transcript output. */
	UFUNCTION(BlueprintCallable, meta = (BlueprintInternalUseOnly = "true", AdvancedDisplay = "Formats", DisplayName = "GGen Run Transcript"), Category = "GGen")
	static UGGenRunTranscriptAction* RunTranscript(UGGenSession* Session, const FString& Kind, const FString& Inputs, const FString& Formats);

protected:
	virtual void Succeed(const FGGenOutput& Output) override;
};
