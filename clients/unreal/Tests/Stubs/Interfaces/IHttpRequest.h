#pragma once
#include "UnrealStubs.h"
#include "Interfaces/IHttpResponse.h"
#include "Serialization/Archive.h"

class IHttpRequest;
using FHttpRequestPtr = TSharedPtr<IHttpRequest, ESPMode::ThreadSafe>;

enum class EHttpRequestDelegateThreadPolicy : uint8
{
	CompleteOnGameThread = 0,
	CompleteOnHttpThread
};

class FHttpRequestCompleteDelegate
{
public:
	template <typename F> void BindLambda(F&& Function)
	{
		static_assert(std::is_invocable_v<F&, FHttpRequestPtr, FHttpResponsePtr, bool>);
	}
};

class IHttpRequest
{
public:
	virtual ~IHttpRequest() = default;
	virtual void SetURL(const FString& URL) = 0;
	virtual void SetVerb(const FString& Verb) = 0;
	virtual void SetDelegateThreadPolicy(EHttpRequestDelegateThreadPolicy InThreadPolicy) = 0;
	virtual void SetTimeout(float InTimeoutSecs) = 0;
	virtual void SetActivityTimeout(float InTimeoutSecs) = 0;
	virtual bool SetResponseBodyReceiveStream(TSharedRef<FArchive> Stream) = 0;
	virtual FHttpRequestCompleteDelegate& OnProcessRequestComplete() = 0;
	virtual bool ProcessRequest() = 0;
	virtual void CancelRequest() = 0;
};
