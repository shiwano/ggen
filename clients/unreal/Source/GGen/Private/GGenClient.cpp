#include "GGenClient.h"

DEFINE_LOG_CATEGORY(LogGGen);

const FGGenOutput* FGGenResult::FindByType(const FString& Type) const
{
	for (const TPair<FString, FGGenOutput>& Pair : Outputs)
	{
		if (Pair.Value.Type == Type)
		{
			return &Pair.Value;
		}
	}
	return nullptr;
}

void FGGenCancellation::Cancel() const
{
	if (Stop)
	{
		Stop->Source.request_stop();
	}
}

namespace GGenDetail
{
FGGenError NewError(const FString& Code, const FString& Message, const FString& Field)
{
	FGGenError Error;
	Error.Code = Code;
	Error.Message = Message;
	Error.Field = Field;
	return Error;
}

FGGenError CurrentError()
{
	try
	{
		throw;
	}
	catch (const ggen::GGenError& Thrown)
	{
		FGGenError Error = NewError(FromUtf8(Thrown.code()), FromUtf8(Thrown.what()));
		if (Thrown.field())
		{
			Error.Field = FromUtf8(*Thrown.field());
		}
		for (const ggen::LogRecord& Record : Thrown.log())
		{
			Error.Log.Add(FromUtf8(Record.level + ": " + Record.message));
		}
		Error.Stderr = FromUtf8(Thrown.process_stderr());
		return Error;
	}
	catch (const std::exception& Thrown)
	{
		return NewError(TEXT("INTERNAL"), FromUtf8(Thrown.what()));
	}
	catch (...)
	{
		return NewError(TEXT("INTERNAL"), TEXT("unknown exception"));
	}
}

FGGenProgress ConvertProgress(const ggen::Progress& Source)
{
	FGGenProgress Progress;
	Progress.Status = FromUtf8(Source.status);
	Progress.QueuePosition = Source.queue_position ? static_cast<int32>(*Source.queue_position) : -1;
	Progress.Fraction = Source.fraction.value_or(-1);
	return Progress;
}

FGGenOutput ConvertOutput(const ggen::Output& Source)
{
	FGGenOutput Output;
	Output.Name = FromUtf8(Source.name);
	Output.Type = FromUtf8(Source.type);
	Output.MediaType = FromUtf8(Source.media_type);
	Output.Size = Source.size;
	Output.Sha256 = FromUtf8(Source.sha256);
	Output.Width = Source.width.value_or(0);
	Output.Height = Source.height.value_or(0);
	Output.Fps = Source.fps.value_or(0);
	Output.Count = Source.count.value_or(0);
	Output.SampleRate = Source.sample_rate.value_or(0);
	Output.Channels = Source.channels.value_or(0);
	Output.Dtype = FromUtf8(Source.dtype.value_or(std::string()));
	Output.ByteOrder = FromUtf8(Source.byte_order.value_or(std::string()));
	Output.Layout = FromUtf8(Source.layout.value_or(std::string()));
	if (Source.audio)
	{
		Output.SampleRate = Source.audio->sample_rate;
		Output.Channels = Source.audio->channels;
	}
	if (Source.type == "images")
	{
		for (const ggen::Output& Item : Source.items)
		{
			Output.Images.Add(FromPath(Item.file()));
		}
	}
	else
	{
		Output.Path = FromPath(Source.file());
	}
	Output.Handle = MakeShared<FGGenOutputHandle>(Source);
	return Output;
}

FGGenResult ConvertResult(const ggen::Result& Source)
{
	FGGenResult Result;
	for (const auto& [Name, Output] : Source.outputs())
	{
		Result.Outputs.Add(FromUtf8(Name), ConvertOutput(Output));
	}
	Result.Request = FromUtf8(Source.request().dump());
	return Result;
}

ggen::json ParseObject(const FString& Text, const char* Field)
{
	if (Text.TrimStartAndEnd().IsEmpty())
	{
		return nullptr;
	}
	ggen::json Value = ggen::json::parse(ToUtf8(Text), nullptr, false);
	if (!Value.is_object())
	{
		throw ggen::GGenError("INPUT_INVALID", std::string(Field) + " is not a JSON object", Field);
	}
	return Value;
}

void LogRecord(const ggen::LogRecord& Record)
{
	const FString Message = FromUtf8(Record.message);
	if (Record.level == "error")
	{
		UE_LOG(LogGGen, Error, TEXT("%s"), *Message);
	}
	else if (Record.level == "warn" || Record.level == "warning")
	{
		UE_LOG(LogGGen, Warning, TEXT("%s"), *Message);
	}
	else
	{
		UE_LOG(LogGGen, Log, TEXT("%s"), *Message);
	}
}
} // namespace GGenDetail
