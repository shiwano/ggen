#pragma once

#include "CoreMinimal.h"
#include "GGenContentActions.h"
#include "GGenRunAction.h"
#include "GGenSession.h"
#include "GGenTypes.h"
#include "GGenAsyncActions.generated.h"

class UFileMediaSource;
class USoundWave;
class UTexture2D;

DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FGGenDownloadProgressPin, const FGGenDownloadProgress&, Progress);
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FGGenSessionPin, UGGenSession*, Session);
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FGGenImagePin, UTexture2D*, Texture, const FGGenOutput&, Output);
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FGGenImagesPin, const TArray<UTexture2D*>&, Textures, const FGGenOutput&,
                                             Output);
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FGGenAudioPin, USoundWave*, Sound, const FGGenOutput&, Output);
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FGGenVideoPin, UFileMediaSource*, MediaSource, const FGGenOutput&, Output);
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FGGenBundledPin);
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FGGenBundleProgressPin, const FString&, Kind, const FGGenProgress&,
                                             Progress);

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
	                                     const FString& Formats);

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
	                                       const FString& Formats);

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
	                                     const FString& Formats);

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
