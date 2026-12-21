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

/** The base of the generate nodes. */
UCLASS(Abstract)
class GGEN_API UGGenGenerateAction : public UGGenAsyncAction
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
	virtual void Succeed(const FGGenOutput& Output) PURE_VIRTUAL(UGGenGenerateAction::Succeed, );

	FString Type;

private:
	UPROPERTY()
	TObjectPtr<UGGenSession> Target;

	FGGenRequest Request;
};

UCLASS()
class GGEN_API UGGenGenerateImageAction : public UGGenGenerateAction
{
	GENERATED_BODY()

public:
	UPROPERTY(BlueprintAssignable)
	FGGenImagePin OnSucceeded;

	/** Runs a job and converts its image output. Formats is a JSON object; a video.* kind needs a frame. */
	UFUNCTION(BlueprintCallable,
	          meta = (BlueprintInternalUseOnly = "true", AdvancedDisplay = "Formats",
	                  DisplayName = "GGen Generate Image"),
	          Category = "GGen")
	static UGGenGenerateImageAction* GenerateImage(UGGenSession* Session, const FString& Kind, const FString& Inputs,
	                                               const FString& Params, const FString& Formats);

protected:
	virtual void Succeed(const FGGenOutput& Output) override;
};

UCLASS()
class GGEN_API UGGenGenerateImagesAction : public UGGenGenerateAction
{
	GENERATED_BODY()

public:
	UPROPERTY(BlueprintAssignable)
	FGGenImagesPin OnSucceeded;

	/** Runs a video.* job for its frames, with Formats {"images": "png"} unless given. */
	UFUNCTION(BlueprintCallable,
	          meta = (BlueprintInternalUseOnly = "true", AdvancedDisplay = "Formats",
	                  DisplayName = "GGen Generate Images"),
	          Category = "GGen")
	static UGGenGenerateImagesAction* GenerateImages(UGGenSession* Session, const FString& Kind, const FString& Inputs,
	                                                 const FString& Params, const FString& Formats);

protected:
	virtual void Succeed(const FGGenOutput& Output) override;
};

UCLASS()
class GGEN_API UGGenGenerateAudioAction : public UGGenGenerateAction
{
	GENERATED_BODY()

public:
	UPROPERTY(BlueprintAssignable)
	FGGenAudioPin OnSucceeded;

	/** Runs a job and converts its audio output, with Formats {"audio": "wav"} unless given. */
	UFUNCTION(BlueprintCallable,
	          meta = (BlueprintInternalUseOnly = "true", AdvancedDisplay = "Formats",
	                  DisplayName = "GGen Generate Audio"),
	          Category = "GGen")
	static UGGenGenerateAudioAction* GenerateAudio(UGGenSession* Session, const FString& Kind, const FString& Inputs,
	                                               const FString& Params, const FString& Formats);

protected:
	virtual void Succeed(const FGGenOutput& Output) override;
};

UCLASS()
class GGEN_API UGGenGenerateVideoAction : public UGGenGenerateAction
{
	GENERATED_BODY()

public:
	UPROPERTY(BlueprintAssignable)
	FGGenVideoPin OnSucceeded;

	/** Runs a job and returns a media source of its video output. */
	UFUNCTION(BlueprintCallable,
	          meta = (BlueprintInternalUseOnly = "true", AdvancedDisplay = "Formats",
	                  DisplayName = "GGen Generate Video"),
	          Category = "GGen")
	static UGGenGenerateVideoAction* GenerateVideo(UGGenSession* Session, const FString& Kind, const FString& Inputs,
	                                               const FString& Params, const FString& Formats);

protected:
	virtual void Succeed(const FGGenOutput& Output) override;
};

UCLASS()
class GGEN_API UGGenGenerateTranscriptAction : public UGGenGenerateAction
{
	GENERATED_BODY()

public:
	UPROPERTY(BlueprintAssignable)
	FGGenTranscriptPin OnSucceeded;

	/** Runs a job and reads its transcript output. */
	UFUNCTION(BlueprintCallable,
	          meta = (BlueprintInternalUseOnly = "true", AdvancedDisplay = "Formats",
	                  DisplayName = "GGen Generate Transcript"),
	          Category = "GGen")
	static UGGenGenerateTranscriptAction* GenerateTranscript(UGGenSession* Session, const FString& Kind,
	                                                         const FString& Inputs, const FString& Params,
	                                                         const FString& Formats);

protected:
	virtual void Succeed(const FGGenOutput& Output) override;
};

UCLASS()
class GGEN_API UGGenGenerateBeatsAction : public UGGenGenerateAction
{
	GENERATED_BODY()

public:
	UPROPERTY(BlueprintAssignable)
	FGGenBeatsPin OnSucceeded;

	/** Runs a job and reads its beats output. */
	UFUNCTION(BlueprintCallable,
	          meta = (BlueprintInternalUseOnly = "true", AdvancedDisplay = "Formats",
	                  DisplayName = "GGen Generate Beats"),
	          Category = "GGen")
	static UGGenGenerateBeatsAction* GenerateBeats(UGGenSession* Session, const FString& Kind, const FString& Inputs,
	                                               const FString& Params, const FString& Formats);

protected:
	virtual void Succeed(const FGGenOutput& Output) override;
};

UCLASS()
class GGEN_API UGGenGenerateEmbeddingAction : public UGGenGenerateAction
{
	GENERATED_BODY()

public:
	UPROPERTY(BlueprintAssignable)
	FGGenEmbeddingPin OnSucceeded;

	/** Runs a job and reads its embedding output. */
	UFUNCTION(BlueprintCallable,
	          meta = (BlueprintInternalUseOnly = "true", AdvancedDisplay = "Formats",
	                  DisplayName = "GGen Generate Embedding"),
	          Category = "GGen")
	static UGGenGenerateEmbeddingAction* GenerateEmbedding(UGGenSession* Session, const FString& Kind,
	                                                       const FString& Inputs, const FString& Params,
	                                                       const FString& Formats);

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
