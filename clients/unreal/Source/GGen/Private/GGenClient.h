#pragma once

#include "CoreMinimal.h"
#include "Async/Async.h"
#include "GGenTypes.h"

THIRD_PARTY_INCLUDES_START
#include <atomic>
#include <exception>
#include <filesystem>
#include <optional>
#include <stop_token>
#include <string>
#include "ggen/ggen.hpp"
THIRD_PARTY_INCLUDES_END

struct FGGenClient
{
	explicit FGGenClient(ggen::GGen&& InGGen) : GGen(MoveTemp(InGGen)) {}

	ggen::GGen GGen;
};

struct FGGenOutputHandle
{
	explicit FGGenOutputHandle(ggen::Output InOutput) : Output(MoveTemp(InOutput)) {}

	ggen::Output Output;
};

struct FGGenStop
{
	std::stop_source Source;
};

namespace GGenDetail
{
inline std::string ToUtf8(const FString& Text)
{
	FTCHARToUTF8 Converted(*Text);
	return std::string(reinterpret_cast<const char*>(Converted.Get()), Converted.Length());
}

inline FString FromUtf8(const std::string& Text)
{
	FUTF8ToTCHAR Converted(Text.data(), static_cast<int32>(Text.size()));
	return FString(Converted.Length(), Converted.Get());
}

inline std::filesystem::path ToPath(const FString& Path)
{
	const std::string Utf8 = ToUtf8(Path);
	return std::filesystem::path(std::u8string(Utf8.begin(), Utf8.end()));
}

inline FString FromPath(const std::filesystem::path& Path)
{
	const std::u8string Utf8 = Path.u8string();
	return FromUtf8(std::string(Utf8.begin(), Utf8.end()));
}

inline std::optional<std::string> Optional(const FString& Text)
{
	return Text.IsEmpty() ? std::nullopt : std::optional<std::string>(ToUtf8(Text));
}

FGGenError NewError(const FString& Code, const FString& Message, const FString& Field = FString());
/** The error of the exception being handled. */
FGGenError CurrentError();
FGGenProgress ConvertProgress(const ggen::Progress& Source);
FGGenOutput ConvertOutput(const ggen::Output& Source);
FGGenResult ConvertResult(const ggen::Result& Source);
/** The JSON object in Text, or null for empty text; throws ggen::GGenError INPUT_INVALID with Field otherwise. */
ggen::json ParseObject(const FString& Text, const char* Field);
void LogRecord(const ggen::LogRecord& Record);

/** Runs Fn on the game thread: at once there, else queued. */
template <typename FnType> void OnGameThread(FnType&& Fn)
{
	if (IsInGameThread())
	{
		Fn();
	}
	else
	{
		AsyncTask(ENamedThreads::GameThread, Forward<FnType>(Fn));
	}
}
} // namespace GGenDetail
