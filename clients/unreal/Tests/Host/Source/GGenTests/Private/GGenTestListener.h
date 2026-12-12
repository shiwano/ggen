#pragma once

#include "CoreMinimal.h"
#include "GGenTypes.h"
#include "UObject/Object.h"
#include "GGenTestListener.generated.h"

class UFileMediaSource;
class UGGenSession;
class USoundWave;
class UTexture2D;

UCLASS()
class UGGenTestListener : public UObject
{
	GENERATED_BODY()

public:
	TFunction<void(UGGenSession*)> Opened;
	TFunction<void(UTexture2D*, const FGGenOutput&)> Image;
	TFunction<void(const FGGenError&)> Failed;
	int32 ProgressCount = 0;

	UFUNCTION()
	void OnOpened(UGGenSession* Session) { Opened(Session); }

	UFUNCTION()
	void OnImage(UTexture2D* Texture, const FGGenOutput& Output) { Image(Texture, Output); }

	UFUNCTION()
	void OnFailed(const FGGenError& Error) { Failed(Error); }

	UFUNCTION()
	void OnProgress(const FGGenProgress& Progress) { ++ProgressCount; }
};
