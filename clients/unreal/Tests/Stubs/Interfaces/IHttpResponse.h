#pragma once
#include "UnrealStubs.h"

class IHttpResponse
{
public:
	virtual ~IHttpResponse() = default;
	virtual int32 GetResponseCode() const = 0;
};

using FHttpResponsePtr = TSharedPtr<IHttpResponse, ESPMode::ThreadSafe>;
