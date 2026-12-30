#pragma once

#include "CoreMinimal.h"
#include "Engine/CancellableAsyncAction.h"
#include "GGenSession.h"
#include "GGenTypes.h"
#include "GGenRunAction.generated.h"

DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FGGenProgressPin, const FGGenProgress&, Progress);
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FGGenFailedPin, const FGGenError&, Error);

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
	void Init(UGGenSession* InSession, const FString& Kind, const FString& Inputs, const FString& Formats,
	          const FString& DefaultFormats);
	/** Converts the output of Type and fires the success pin. */
	virtual void Succeed(const FGGenOutput& Output) PURE_VIRTUAL(UGGenRunAction::Succeed, );

	FString Type;

private:
	UPROPERTY()
	TObjectPtr<UGGenSession> Target;

	FGGenRequest Request;
};
