#pragma once

#include "GGenClient.h"

THIRD_PARTY_INCLUDES_START
#include <array>
#include <fstream>
#include <type_traits>
#include <vector>
THIRD_PARTY_INCLUDES_END

/** ConvertContent sets a field of a struct from the C++ client's; the overloads of the structs are generated. */
namespace GGenDetail
{
template <typename F, typename T>
    requires(std::is_arithmetic_v<F> && std::is_arithmetic_v<T>)
void ConvertContent(F From, T& To)
{
	To = From;
}

inline void ConvertContent(const std::string& From, FString& To)
{
	To = FromUtf8(From);
}

template <typename F, typename T> void ConvertContent(const std::optional<F>& From, T& To)
{
	if (From)
	{
		ConvertContent(*From, To);
	}
}

template <typename F, typename T> void ConvertContent(const std::vector<F>& From, TArray<T>& To);

/** Appends, so that a matrix is flattened row by row. */
template <typename F, std::size_t N, typename T> void ConvertContent(const std::array<F, N>& From, TArray<T>& To)
{
	for (const F& Item : From)
	{
		if constexpr (std::is_arithmetic_v<F>)
		{
			To.Add(Item);
		}
		else
		{
			ConvertContent(Item, To);
		}
	}
}

template <typename F, typename T> void ConvertContent(const std::vector<F>& From, TArray<T>& To)
{
	for (const F& Item : From)
	{
		if constexpr (requires { std::tuple_size<F>::value; })
		{
			ConvertContent(Item, To);
		}
		else
		{
			T Added{};
			ConvertContent(Item, Added);
			To.Add(MoveTemp(Added));
		}
	}
}

/** The JSON in the file of Output as a TSource, converted, or empty with Error set. */
template <typename TSource, typename TResult>
TResult ReadContent(const FGGenOutput& Output, const TCHAR* Type, const TCHAR* Refusal, FGGenError& Error)
{
	TResult Result;
	if (Output.Type != Type)
	{
		Error = NewError(TEXT("INPUT_INVALID"), Output.Name + Refusal);
		return Result;
	}
	FString Path;
	if (!CurrentPath(Output, -1, Path, Error))
	{
		return Result;
	}
	try
	{
		std::ifstream In(ToPath(Path), std::ios::binary);
		if (!In)
		{
			Error = NewError(TEXT("INTERNAL"), Path + TEXT(": cannot read the file"));
			return Result;
		}
		ConvertContent(ggen::json::parse(In).get<TSource>(), Result);
		return Result;
	}
	catch (...)
	{
		Error = CurrentError();
		return TResult();
	}
}
} // namespace GGenDetail
