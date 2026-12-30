// Defines the C++ client's http_get with the engine's HTTP module in place of its curl command.
#include "GGenClient.h"
#include "HttpModule.h"
#include "Interfaces/IHttpRequest.h"
#include "Interfaces/IHttpResponse.h"
#include "Serialization/Archive.h"

THIRD_PARTY_INCLUDES_START
#include <chrono>
#include <condition_variable>
#include <functional>
#include <mutex>
#include <string_view>
#include "src/http.hpp"
THIRD_PARTY_INCLUDES_END

namespace
{
class FGGenTransfer final : public FArchive
{
public:
	explicit FGGenTransfer(const std::function<void(std::string_view)>& InSink) : Sink(&InSink) { SetIsSaving(true); }

	virtual void Serialize(void* Data, int64 Length) override
	{
		std::lock_guard Lock(Mutex);
		if (!Sink || Failure)
		{
			return;
		}
		try
		{
			(*Sink)(std::string_view(static_cast<const char*>(Data), static_cast<std::size_t>(Length)));
		}
		catch (...)
		{
			Failure = std::current_exception();
			Changed.notify_all();
		}
		LastData = std::chrono::steady_clock::now();
	}

	void Complete(bool bInConnected, int32 InStatus)
	{
		std::lock_guard Lock(Mutex);
		bDone = true;
		bConnected = bInConnected;
		Status = InStatus;
		Changed.notify_all();
	}

	// Waits until the request completes, the sink fails, `Stop` is requested or no data came for `Idle`; returns
	// false for the last.
	bool Wait(std::stop_token Stop, std::chrono::steady_clock::duration Idle)
	{
		std::unique_lock Lock(Mutex);
		LastData = std::chrono::steady_clock::now();
		while (!Changed.wait_until(Lock, Stop, LastData + Idle,
		                           [this]
		                           {
			                           return bDone || Failure;
		                           }))
		{
			if (Stop.stop_requested())
			{
				return true;
			}
			if (std::chrono::steady_clock::now() >= LastData + Idle)
			{
				return false;
			}
		}
		return true;
	}

	// After this, nothing reaches the sink, which may then go away.
	void Detach(bool& bOutDone, bool& bOutConnected, int32& OutStatus, std::exception_ptr& OutFailure)
	{
		std::lock_guard Lock(Mutex);
		Sink = nullptr;
		bOutDone = bDone;
		bOutConnected = bConnected;
		OutStatus = Status;
		OutFailure = Failure;
	}

private:
	std::mutex Mutex;
	std::condition_variable_any Changed;
	const std::function<void(std::string_view)>* Sink;
	std::exception_ptr Failure;
	bool bDone = false;
	bool bConnected = false;
	int32 Status = 0;
	std::chrono::steady_clock::time_point LastData;
};
} // namespace

namespace ggen::detail
{
void http_get(const std::string& url, const std::function<void(std::string_view)>& sink, std::stop_token stop,
              std::chrono::milliseconds idle_timeout)
{
	if (stop.stop_requested())
	{
		throw Stopped();
	}
	TSharedRef<FGGenTransfer, ESPMode::ThreadSafe> Transfer = MakeShared<FGGenTransfer, ESPMode::ThreadSafe>(sink);
	TSharedRef<IHttpRequest, ESPMode::ThreadSafe> Request = FHttpModule::Get().CreateRequest();
	Request->SetURL(GGenDetail::FromUtf8(url));
	Request->SetVerb(TEXT("GET"));
	Request->SetDelegateThreadPolicy(EHttpRequestDelegateThreadPolicy::CompleteOnHttpThread);
	Request->SetTimeout(0);
	Request->SetActivityTimeout(0);
	if (!Request->SetResponseBodyReceiveStream(Transfer))
	{
		throw HttpError("the HTTP module cannot stream a response body");
	}
	Request->OnProcessRequestComplete().BindLambda(
	    [Transfer](FHttpRequestPtr, FHttpResponsePtr Response, bool bConnected)
	    {
		    Transfer->Complete(bConnected, Response ? Response->GetResponseCode() : 0);
	    });
	if (!Request->ProcessRequest())
	{
		throw HttpError("cannot start a request to " + url);
	}
	const bool bActive = Transfer->Wait(stop, idle_timeout);

	bool bDone;
	bool bConnected;
	int32 Status;
	std::exception_ptr Failure;
	Transfer->Detach(bDone, bConnected, Status, Failure);
	if (!bDone)
	{
		Request->CancelRequest();
	}
	if (Failure)
	{
		std::rethrow_exception(Failure);
	}
	if (!bDone && !bActive)
	{
		throw HttpError("no data for " + std::to_string(idle_timeout.count()) + " ms");
	}
	if (!bDone)
	{
		throw Stopped();
	}
	if (!bConnected)
	{
		throw HttpError("cannot connect to " + url);
	}
	if (Status < 200 || Status >= 300)
	{
		throw HttpError("HTTP " + std::to_string(Status));
	}
}
} // namespace ggen::detail
