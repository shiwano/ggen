#pragma once
#include "UnrealStubs.h"

class FModuleManager
{
public:
	template <typename T> static T& LoadModuleChecked(const TCHAR* Name)
	{
		static T Module;
		return Module;
	}
};
