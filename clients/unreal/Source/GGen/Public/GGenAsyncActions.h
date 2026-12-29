#pragma once

#include "CoreMinimal.h"
#include "Engine/CancellableAsyncAction.h"
#include "GGenSession.h"
#include "GGenTypes.h"
#include "GGenAsyncActions.generated.h"

class UFileMediaSource;
class USoundWave;
class UTexture2D;

DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FGGenProgressPin, const FGGenProgress&, Progress);
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FGGenDownloadProgressPin, const FGGenDownloadProgress&, Progress);
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FGGenFailedPin, const FGGenError&, Error);
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FGGenSessionPin, UGGenSession*, Session);
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FGGenImagePin, UTexture2D*, Texture, const FGGenOutput&, Output);
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FGGenImagesPin, const TArray<UTexture2D*>&, Textures, const FGGenOutput&,
                                             Output);
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FGGenAudioPin, USoundWave*, Sound, const FGGenOutput&, Output);
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FGGenVideoPin, UFileMediaSource*, MediaSource, const FGGenOutput&, Output);
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FGGenTranscriptPin, const FGGenTranscript&, Transcript, const FGGenOutput&,
                                             Output);
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FGGenBeatsPin, const FGGenBeats&, Beats, const FGGenOutput&, Output);
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FGGenEmbeddingPin, const FGGenEmbedding&, Embedding, const FGGenOutput&,
                                             Output);
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FGGenDetectionsPin, const FGGenDetections&, Detections, const FGGenOutput&,
                                             Output);
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FGGenShotsPin, const FGGenShots&, Shots, const FGGenOutput&, Output);
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FGGenTracksPin, const FGGenTracks&, Tracks, const FGGenOutput&, Output);
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FGGenPosesPin, const FGGenPoses&, Poses, const FGGenOutput&, Output);
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FGGenFacesPin, const FGGenFaces&, Faces, const FGGenOutput&, Output);
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FGGenCaptionPin, const FGGenCaption&, Caption, const FGGenOutput&, Output);
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FGGenClassesPin, const FGGenClasses&, Classes, const FGGenOutput&, Output);
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FGGenTrajectoriesPin, const FGGenTrajectories&, Trajectories,
                                             const FGGenOutput&, Output);
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FGGenCamerasPin, const FGGenCameras&, Cameras, const FGGenOutput&, Output);
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FGGenBundledPin);
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FGGenBundleProgressPin, const FString&, Kind, const FGGenProgress&,
                                             Progress);

/** The base of the nodes. Cancel stops the open or the job, and no pin fires after it. */
UCLASS(Abstract)
class GGEN_API UGGenAsyncAction : public UCancellableAsyncAction
{
	GENERATED_BODY()

public:
	UPROPERTY(BlueprintAssignable)
	FGGenFailedPin OnFailed;

	virtual void Cancel() override;
	virtual bool IsActive() const override;

protected:
	void Started(FGGenCancellation InCancellation);
	void Fail(const FGGenError& Error);
	void Finish();

	FGGenCancellation Cancellation;
	bool bActive = false;
};

UCLASS()
class GGEN_API UGGenOpenSessionAction : public UGGenAsyncAction
{
	GENERATED_BODY()

public:
	UPROPERTY(BlueprintAssignable)
	FGGenDownloadProgressPin OnProgress;

	UPROPERTY(BlueprintAssignable)
	FGGenSessionPin OnOpened;

	/** Opens a session. The caller closes it, or it closes when nothing references it. */
	UFUNCTION(BlueprintCallable, meta = (BlueprintInternalUseOnly = "true", DisplayName = "Open GGen Session"),
	          Category = "GGen")
	static UGGenOpenSessionAction* OpenGGenSession(const FGGenOptions& Options);

	virtual void Activate() override;

private:
	FGGenOptions OpenOptions;
};

/** The base of the run nodes. */
UCLASS(Abstract)
class GGEN_API UGGenRunAction : public UGGenAsyncAction
{
	GENERATED_BODY()

public:
	UPROPERTY(BlueprintAssignable)
	FGGenProgressPin OnProgress;

	virtual void Activate() override;

protected:
	void Init(UGGenSession* InSession, const FString& Kind, const FString& Inputs, const FString& Params,
	          const FString& Formats, const FString& DefaultFormats);
	/** Converts the output of Type and fires the success pin. */
	virtual void Succeed(const FGGenOutput& Output) PURE_VIRTUAL(UGGenRunAction::Succeed, );

	FString Type;

private:
	UPROPERTY()
	TObjectPtr<UGGenSession> Target;

	FGGenRequest Request;
};

UCLASS()
class GGEN_API UGGenRunImageAction : public UGGenRunAction
{
	GENERATED_BODY()

public:
	UPROPERTY(BlueprintAssignable)
	FGGenImagePin OnSucceeded;

	/** Runs a job and converts its image output. Formats is a JSON object; a video.* kind needs a frame. */
	UFUNCTION(BlueprintCallable,
	          meta = (BlueprintInternalUseOnly = "true", AdvancedDisplay = "Formats", DisplayName = "GGen Run Image"),
	          Category = "GGen")
	static UGGenRunImageAction* RunImage(UGGenSession* Session, const FString& Kind, const FString& Inputs,
	                                     const FString& Params, const FString& Formats);

protected:
	virtual void Succeed(const FGGenOutput& Output) override;
};

UCLASS()
class GGEN_API UGGenRunImagesAction : public UGGenRunAction
{
	GENERATED_BODY()

public:
	UPROPERTY(BlueprintAssignable)
	FGGenImagesPin OnSucceeded;

	/** Runs a video.* job for its frames, with Formats {"images": "png"} unless given. */
	UFUNCTION(BlueprintCallable,
	          meta = (BlueprintInternalUseOnly = "true", AdvancedDisplay = "Formats", DisplayName = "GGen Run Images"),
	          Category = "GGen")
	static UGGenRunImagesAction* RunImages(UGGenSession* Session, const FString& Kind, const FString& Inputs,
	                                       const FString& Params, const FString& Formats);

protected:
	virtual void Succeed(const FGGenOutput& Output) override;
};

UCLASS()
class GGEN_API UGGenRunAudioAction : public UGGenRunAction
{
	GENERATED_BODY()

public:
	UPROPERTY(BlueprintAssignable)
	FGGenAudioPin OnSucceeded;

	/** Runs a job and converts its audio output, with Formats {"audio": "wav"} unless given. */
	UFUNCTION(BlueprintCallable,
	          meta = (BlueprintInternalUseOnly = "true", AdvancedDisplay = "Formats", DisplayName = "GGen Run Audio"),
	          Category = "GGen")
	static UGGenRunAudioAction* RunAudio(UGGenSession* Session, const FString& Kind, const FString& Inputs,
	                                     const FString& Params, const FString& Formats);

protected:
	virtual void Succeed(const FGGenOutput& Output) override;
};

UCLASS()
class GGEN_API UGGenRunVideoAction : public UGGenRunAction
{
	GENERATED_BODY()

public:
	UPROPERTY(BlueprintAssignable)
	FGGenVideoPin OnSucceeded;

	/** Runs a job and returns a media source of its video output. */
	UFUNCTION(BlueprintCallable,
	          meta = (BlueprintInternalUseOnly = "true", AdvancedDisplay = "Formats", DisplayName = "GGen Run Video"),
	          Category = "GGen")
	static UGGenRunVideoAction* RunVideo(UGGenSession* Session, const FString& Kind, const FString& Inputs,
	                                     const FString& Params, const FString& Formats);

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
	UFUNCTION(BlueprintCallable,
	          meta = (BlueprintInternalUseOnly = "true", AdvancedDisplay = "Formats",
	                  DisplayName = "GGen Run Transcript"),
	          Category = "GGen")
	static UGGenRunTranscriptAction* RunTranscript(UGGenSession* Session, const FString& Kind, const FString& Inputs,
	                                               const FString& Params, const FString& Formats);

protected:
	virtual void Succeed(const FGGenOutput& Output) override;
};

UCLASS()
class GGEN_API UGGenRunBeatsAction : public UGGenRunAction
{
	GENERATED_BODY()

public:
	UPROPERTY(BlueprintAssignable)
	FGGenBeatsPin OnSucceeded;

	/** Runs a job and reads its beats output. */
	UFUNCTION(BlueprintCallable,
	          meta = (BlueprintInternalUseOnly = "true", AdvancedDisplay = "Formats", DisplayName = "GGen Run Beats"),
	          Category = "GGen")
	static UGGenRunBeatsAction* RunBeats(UGGenSession* Session, const FString& Kind, const FString& Inputs,
	                                     const FString& Params, const FString& Formats);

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
	UFUNCTION(BlueprintCallable,
	          meta = (BlueprintInternalUseOnly = "true", AdvancedDisplay = "Formats",
	                  DisplayName = "GGen Run Embedding"),
	          Category = "GGen")
	static UGGenRunEmbeddingAction* RunEmbedding(UGGenSession* Session, const FString& Kind, const FString& Inputs,
	                                             const FString& Params, const FString& Formats);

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
	UFUNCTION(BlueprintCallable,
	          meta = (BlueprintInternalUseOnly = "true", AdvancedDisplay = "Formats",
	                  DisplayName = "GGen Run Detections"),
	          Category = "GGen")
	static UGGenRunDetectionsAction* RunDetections(UGGenSession* Session, const FString& Kind, const FString& Inputs,
	                                               const FString& Params, const FString& Formats);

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
	UFUNCTION(BlueprintCallable,
	          meta = (BlueprintInternalUseOnly = "true", AdvancedDisplay = "Formats", DisplayName = "GGen Run Shots"),
	          Category = "GGen")
	static UGGenRunShotsAction* RunShots(UGGenSession* Session, const FString& Kind, const FString& Inputs,
	                                     const FString& Params, const FString& Formats);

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
	UFUNCTION(BlueprintCallable,
	          meta = (BlueprintInternalUseOnly = "true", AdvancedDisplay = "Formats", DisplayName = "GGen Run Tracks"),
	          Category = "GGen")
	static UGGenRunTracksAction* RunTracks(UGGenSession* Session, const FString& Kind, const FString& Inputs,
	                                       const FString& Params, const FString& Formats);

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
	UFUNCTION(BlueprintCallable,
	          meta = (BlueprintInternalUseOnly = "true", AdvancedDisplay = "Formats", DisplayName = "GGen Run Poses"),
	          Category = "GGen")
	static UGGenRunPosesAction* RunPoses(UGGenSession* Session, const FString& Kind, const FString& Inputs,
	                                     const FString& Params, const FString& Formats);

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
	UFUNCTION(BlueprintCallable,
	          meta = (BlueprintInternalUseOnly = "true", AdvancedDisplay = "Formats", DisplayName = "GGen Run Faces"),
	          Category = "GGen")
	static UGGenRunFacesAction* RunFaces(UGGenSession* Session, const FString& Kind, const FString& Inputs,
	                                     const FString& Params, const FString& Formats);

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
	UFUNCTION(BlueprintCallable,
	          meta = (BlueprintInternalUseOnly = "true", AdvancedDisplay = "Formats", DisplayName = "GGen Run Caption"),
	          Category = "GGen")
	static UGGenRunCaptionAction* RunCaption(UGGenSession* Session, const FString& Kind, const FString& Inputs,
	                                         const FString& Params, const FString& Formats);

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
	UFUNCTION(BlueprintCallable,
	          meta = (BlueprintInternalUseOnly = "true", AdvancedDisplay = "Formats", DisplayName = "GGen Run Classes"),
	          Category = "GGen")
	static UGGenRunClassesAction* RunClasses(UGGenSession* Session, const FString& Kind, const FString& Inputs,
	                                         const FString& Params, const FString& Formats);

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
	UFUNCTION(BlueprintCallable,
	          meta = (BlueprintInternalUseOnly = "true", AdvancedDisplay = "Formats",
	                  DisplayName = "GGen Run Trajectories"),
	          Category = "GGen")
	static UGGenRunTrajectoriesAction* RunTrajectories(UGGenSession* Session, const FString& Kind,
	                                                   const FString& Inputs, const FString& Params,
	                                                   const FString& Formats);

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
	UFUNCTION(BlueprintCallable,
	          meta = (BlueprintInternalUseOnly = "true", AdvancedDisplay = "Formats", DisplayName = "GGen Run Cameras"),
	          Category = "GGen")
	static UGGenRunCamerasAction* RunCameras(UGGenSession* Session, const FString& Kind, const FString& Inputs,
	                                         const FString& Params, const FString& Formats);

protected:
	virtual void Succeed(const FGGenOutput& Output) override;
};

UCLASS()
class GGEN_API UGGenBundleAction : public UGGenAsyncAction
{
	GENERATED_BODY()

public:
	UPROPERTY(BlueprintAssignable)
	FGGenBundleProgressPin OnProgress;

	UPROPERTY(BlueprintAssignable)
	FGGenBundledPin OnSucceeded;

	/** Writes the binaries and weights to ship. */
	UFUNCTION(BlueprintCallable, meta = (BlueprintInternalUseOnly = "true", DisplayName = "GGen Bundle"),
	          Category = "GGen")
	static UGGenBundleAction* Bundle(const FGGenBundleOptions& Options);

	virtual void Activate() override;

private:
	FGGenBundleOptions BundleOptions;
};
