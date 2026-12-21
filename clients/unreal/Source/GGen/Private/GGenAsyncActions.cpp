#include "GGenAsyncActions.h"

#include "GGenClient.h"
#include "GGenOutputs.h"

using namespace GGenDetail;

void UGGenAsyncAction::Cancel()
{
	Cancellation.Cancel();
	if (bActive)
	{
		bActive = false;
		RemoveFromRoot();
	}
	Super::Cancel();
}

bool UGGenAsyncAction::IsActive() const
{
	return bActive;
}

void UGGenAsyncAction::Started(FGGenCancellation InCancellation)
{
	Cancellation = MoveTemp(InCancellation);
	bActive = true;
	AddToRoot();
}

void UGGenAsyncAction::Fail(const FGGenError& Error)
{
	if (bActive)
	{
		OnFailed.Broadcast(Error);
		Finish();
	}
}

void UGGenAsyncAction::Finish()
{
	if (bActive)
	{
		bActive = false;
		RemoveFromRoot();
		SetReadyToDestroy();
	}
}

UGGenOpenSessionAction* UGGenOpenSessionAction::OpenGGenSession(const FGGenOptions& Options)
{
	UGGenOpenSessionAction* Action = NewObject<UGGenOpenSessionAction>();
	Action->OpenOptions = Options;
	return Action;
}

void UGGenOpenSessionAction::Activate()
{
	TWeakObjectPtr<UGGenOpenSessionAction> Self(this);
	Started(UGGenSession::Open(
	    OpenOptions,
	    [Self](UGGenSession::FOpenResult&& Result)
	    {
		    UGGenOpenSessionAction* Action = Self.Get();
		    if (!Action || !Action->bActive)
		    {
			    return;
		    }
		    if (Result.HasError())
		    {
			    Action->Fail(Result.GetError());
			    return;
		    }
		    Action->OnOpened.Broadcast(Result.GetValue());
		    Action->Finish();
	    },
	    [Self](const FGGenDownloadProgress& Progress)
	    {
		    if (UGGenOpenSessionAction* Action = Self.Get(); Action && Action->bActive)
		    {
			    Action->OnProgress.Broadcast(Progress);
		    }
	    }));
}

void UGGenGenerateAction::Init(UGGenSession* InSession, const FString& Kind, const FString& Inputs,
                               const FString& Params, const FString& Formats, const FString& DefaultFormats)
{
	Target = InSession;
	Request.Kind = Kind;
	Request.Inputs = Inputs;
	Request.Params = Params;
	Request.Formats = Formats.TrimStartAndEnd().IsEmpty() ? DefaultFormats : Formats;
}

void UGGenGenerateAction::Activate()
{
	if (!Target)
	{
		Started(FGGenCancellation());
		Fail(NewError(TEXT("PROCESS_EXITED"), TEXT("no session")));
		return;
	}
	TWeakObjectPtr<UGGenGenerateAction> Self(this);
	Started(Target->Generate(
	    Request,
	    [Self](UGGenSession::FGenerateResult&& Result)
	    {
		    UGGenGenerateAction* Action = Self.Get();
		    if (!Action || !Action->bActive)
		    {
			    return;
		    }
		    if (Result.HasError())
		    {
			    Action->Fail(Result.GetError());
			    return;
		    }
		    const FGGenOutput* Output = Result.GetValue().FindByType(Action->Type);
		    if (!Output)
		    {
			    Action->Fail(
			        NewError(TEXT("INPUT_INVALID"), TEXT("the result has no ") + Action->Type + TEXT(" output")));
			    return;
		    }
		    Action->Succeed(*Output);
		    Action->Finish();
	    },
	    [Self](const FGGenProgress& Progress)
	    {
		    if (UGGenGenerateAction* Action = Self.Get(); Action && Action->bActive)
		    {
			    Action->OnProgress.Broadcast(Progress);
		    }
	    }));
}

UGGenGenerateImageAction* UGGenGenerateImageAction::GenerateImage(UGGenSession* Session, const FString& Kind,
                                                                  const FString& Inputs, const FString& Params,
                                                                  const FString& Formats)
{
	UGGenGenerateImageAction* Action = NewObject<UGGenGenerateImageAction>();
	Action->Type = TEXT("image");
	Action->Init(Session, Kind, Inputs, Params, Formats, FString());
	return Action;
}

void UGGenGenerateImageAction::Succeed(const FGGenOutput& Output)
{
	FGGenError Error;
	if (UTexture2D* Texture = UGGenOutputs::ToTexture2D(Output, Error))
	{
		OnSucceeded.Broadcast(Texture, Output);
	}
	else
	{
		Fail(Error);
	}
}

UGGenGenerateImagesAction* UGGenGenerateImagesAction::GenerateImages(UGGenSession* Session, const FString& Kind,
                                                                     const FString& Inputs, const FString& Params,
                                                                     const FString& Formats)
{
	UGGenGenerateImagesAction* Action = NewObject<UGGenGenerateImagesAction>();
	Action->Type = TEXT("images");
	Action->Init(Session, Kind, Inputs, Params, Formats, TEXT("{\"images\": \"png\"}"));
	return Action;
}

void UGGenGenerateImagesAction::Succeed(const FGGenOutput& Output)
{
	FGGenError Error;
	TArray<UTexture2D*> Textures = UGGenOutputs::ToTexture2DArray(Output, Error);
	if (Textures.Num() == Output.Images.Num())
	{
		OnSucceeded.Broadcast(Textures, Output);
	}
	else
	{
		Fail(Error);
	}
}

UGGenGenerateAudioAction* UGGenGenerateAudioAction::GenerateAudio(UGGenSession* Session, const FString& Kind,
                                                                  const FString& Inputs, const FString& Params,
                                                                  const FString& Formats)
{
	UGGenGenerateAudioAction* Action = NewObject<UGGenGenerateAudioAction>();
	Action->Type = TEXT("audio");
	Action->Init(Session, Kind, Inputs, Params, Formats, TEXT("{\"audio\": \"wav\"}"));
	return Action;
}

void UGGenGenerateAudioAction::Succeed(const FGGenOutput& Output)
{
	FGGenError Error;
	if (USoundWave* Sound = UGGenOutputs::ToSoundWave(Output, Error))
	{
		OnSucceeded.Broadcast(Sound, Output);
	}
	else
	{
		Fail(Error);
	}
}

UGGenGenerateVideoAction* UGGenGenerateVideoAction::GenerateVideo(UGGenSession* Session, const FString& Kind,
                                                                  const FString& Inputs, const FString& Params,
                                                                  const FString& Formats)
{
	UGGenGenerateVideoAction* Action = NewObject<UGGenGenerateVideoAction>();
	Action->Type = TEXT("video");
	Action->Init(Session, Kind, Inputs, Params, Formats, FString());
	return Action;
}

void UGGenGenerateVideoAction::Succeed(const FGGenOutput& Output)
{
	FGGenError Error;
	if (UFileMediaSource* Source = UGGenOutputs::ToMediaSource(Output, Error))
	{
		OnSucceeded.Broadcast(Source, Output);
	}
	else
	{
		Fail(Error);
	}
}

UGGenGenerateTranscriptAction*
UGGenGenerateTranscriptAction::GenerateTranscript(UGGenSession* Session, const FString& Kind, const FString& Inputs,
                                                  const FString& Params, const FString& Formats)
{
	UGGenGenerateTranscriptAction* Action = NewObject<UGGenGenerateTranscriptAction>();
	Action->Type = TEXT("transcript");
	Action->Init(Session, Kind, Inputs, Params, Formats, FString());
	return Action;
}

void UGGenGenerateTranscriptAction::Succeed(const FGGenOutput& Output)
{
	FGGenError Error;
	const FGGenTranscript Transcript = UGGenOutputs::ToTranscript(Output, Error);
	if (Error.Code.IsEmpty())
	{
		OnSucceeded.Broadcast(Transcript, Output);
	}
	else
	{
		Fail(Error);
	}
}

UGGenGenerateBeatsAction* UGGenGenerateBeatsAction::GenerateBeats(UGGenSession* Session, const FString& Kind,
                                                                  const FString& Inputs, const FString& Params,
                                                                  const FString& Formats)
{
	UGGenGenerateBeatsAction* Action = NewObject<UGGenGenerateBeatsAction>();
	Action->Type = TEXT("beats");
	Action->Init(Session, Kind, Inputs, Params, Formats, FString());
	return Action;
}

void UGGenGenerateBeatsAction::Succeed(const FGGenOutput& Output)
{
	FGGenError Error;
	const FGGenBeats Beats = UGGenOutputs::ToBeats(Output, Error);
	if (Error.Code.IsEmpty())
	{
		OnSucceeded.Broadcast(Beats, Output);
	}
	else
	{
		Fail(Error);
	}
}

UGGenGenerateEmbeddingAction*
UGGenGenerateEmbeddingAction::GenerateEmbedding(UGGenSession* Session, const FString& Kind, const FString& Inputs,
                                                const FString& Params, const FString& Formats)
{
	UGGenGenerateEmbeddingAction* Action = NewObject<UGGenGenerateEmbeddingAction>();
	Action->Type = TEXT("embedding");
	Action->Init(Session, Kind, Inputs, Params, Formats, FString());
	return Action;
}

void UGGenGenerateEmbeddingAction::Succeed(const FGGenOutput& Output)
{
	FGGenError Error;
	const FGGenEmbedding Embedding = UGGenOutputs::ToEmbedding(Output, Error);
	if (Error.Code.IsEmpty())
	{
		OnSucceeded.Broadcast(Embedding, Output);
	}
	else
	{
		Fail(Error);
	}
}

UGGenBundleAction* UGGenBundleAction::Bundle(const FGGenBundleOptions& Options)
{
	UGGenBundleAction* Action = NewObject<UGGenBundleAction>();
	Action->BundleOptions = Options;
	return Action;
}

void UGGenBundleAction::Activate()
{
	TWeakObjectPtr<UGGenBundleAction> Self(this);
	Started(UGGenSession::Bundle(
	    BundleOptions,
	    [Self](UGGenSession::FBundleResult&& Result)
	    {
		    UGGenBundleAction* Action = Self.Get();
		    if (!Action || !Action->bActive)
		    {
			    return;
		    }
		    if (Result.HasError())
		    {
			    Action->Fail(Result.GetError());
			    return;
		    }
		    Action->OnSucceeded.Broadcast();
		    Action->Finish();
	    },
	    [Self](const FString& Kind, const FGGenProgress& Progress)
	    {
		    if (UGGenBundleAction* Action = Self.Get(); Action && Action->bActive)
		    {
			    Action->OnProgress.Broadcast(Kind, Progress);
		    }
	    }));
}
