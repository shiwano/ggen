#pragma once
#include "UnrealStubs.h"
#include "Interfaces/IHttpRequest.h"

class FHttpModule : public IModuleInterface
{
public:
	static FHttpModule& Get()
	{
		static FHttpModule Module;
		return Module;
	}
	TSharedRef<IHttpRequest, ESPMode::ThreadSafe> CreateRequest();
};
