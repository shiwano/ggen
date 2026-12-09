#pragma once
#include "UnrealStubs.h"
#include "Interfaces/IHttpRequest.h"

class FHttpModule : public IModuleInterface
{
public:
	static FHttpModule& Get();
	TSharedRef<IHttpRequest, ESPMode::ThreadSafe> CreateRequest();
};
