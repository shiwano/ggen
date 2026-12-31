#include "HttpModule.h"

TSharedRef<IHttpRequest, ESPMode::ThreadSafe> FHttpModule::CreateRequest()
{
	return TSharedRef<IHttpRequest, ESPMode::ThreadSafe>(nullptr);
}

int main()
{
}
