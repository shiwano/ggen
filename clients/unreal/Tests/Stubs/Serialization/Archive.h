#pragma once
#include "UnrealStubs.h"

class FArchive
{
public:
	virtual ~FArchive() = default;
	virtual void Serialize(void* V, int64 Length) {}
	void SetIsSaving(bool bInIsSaving) {}
};
