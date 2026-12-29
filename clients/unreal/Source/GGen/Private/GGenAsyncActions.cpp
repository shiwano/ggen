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

void UGGenRunAction::Init(UGGenSession* InSession, const FString& Kind, const FString& Inputs, const FString& Params,
                          const FString& Formats, const FString& DefaultFormats)
{
	Target = InSession;
	Request.Kind = Kind;
	Request.Inputs = Inputs;
	Request.Params = Params;
	Request.Formats = Formats.TrimStartAndEnd().IsEmpty() ? DefaultFormats : Formats;
}

void UGGenRunAction::Activate()
{
	if (!Target)
	{
		Started(FGGenCancellation());
		Fail(NewError(TEXT("PROCESS_EXITED"), TEXT("no session")));
		return;
	}
	TWeakObjectPtr<UGGenRunAction> Self(this);
	Started(Target->Run(
	    Request,
	    [Self](UGGenSession::FRunResult&& Result)
	    {
		    UGGenRunAction* Action = Self.Get();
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
		    if (UGGenRunAction* Action = Self.Get(); Action && Action->bActive)
		    {
			    Action->OnProgress.Broadcast(Progress);
		    }
	    }));
}

UGGenRunImageAction* UGGenRunImageAction::RunImage(UGGenSession* Session, const FString& Kind, const FString& Inputs,
                                                   const FString& Params, const FString& Formats)
{
	UGGenRunImageAction* Action = NewObject<UGGenRunImageAction>();
	Action->Type = TEXT("image");
	Action->Init(Session, Kind, Inputs, Params, Formats, FString());
	return Action;
}

void UGGenRunImageAction::Succeed(const FGGenOutput& Output)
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

UGGenRunImagesAction* UGGenRunImagesAction::RunImages(UGGenSession* Session, const FString& Kind, const FString& Inputs,
                                                      const FString& Params, const FString& Formats)
{
	UGGenRunImagesAction* Action = NewObject<UGGenRunImagesAction>();
	Action->Type = TEXT("images");
	Action->Init(Session, Kind, Inputs, Params, Formats, TEXT("{\"images\": \"png\"}"));
	return Action;
}

void UGGenRunImagesAction::Succeed(const FGGenOutput& Output)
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

UGGenRunAudioAction* UGGenRunAudioAction::RunAudio(UGGenSession* Session, const FString& Kind, const FString& Inputs,
                                                   const FString& Params, const FString& Formats)
{
	UGGenRunAudioAction* Action = NewObject<UGGenRunAudioAction>();
	Action->Type = TEXT("audio");
	Action->Init(Session, Kind, Inputs, Params, Formats, TEXT("{\"audio\": \"wav\"}"));
	return Action;
}

void UGGenRunAudioAction::Succeed(const FGGenOutput& Output)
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

UGGenRunVideoAction* UGGenRunVideoAction::RunVideo(UGGenSession* Session, const FString& Kind, const FString& Inputs,
                                                   const FString& Params, const FString& Formats)
{
	UGGenRunVideoAction* Action = NewObject<UGGenRunVideoAction>();
	Action->Type = TEXT("video");
	Action->Init(Session, Kind, Inputs, Params, Formats, FString());
	return Action;
}

void UGGenRunVideoAction::Succeed(const FGGenOutput& Output)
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

UGGenRunTranscriptAction* UGGenRunTranscriptAction::RunTranscript(UGGenSession* Session, const FString& Kind,
                                                                  const FString& Inputs, const FString& Params,
                                                                  const FString& Formats)
{
	UGGenRunTranscriptAction* Action = NewObject<UGGenRunTranscriptAction>();
	Action->Type = TEXT("transcript");
	Action->Init(Session, Kind, Inputs, Params, Formats, FString());
	return Action;
}

void UGGenRunTranscriptAction::Succeed(const FGGenOutput& Output)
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

UGGenRunBeatsAction* UGGenRunBeatsAction::RunBeats(UGGenSession* Session, const FString& Kind, const FString& Inputs,
                                                   const FString& Params, const FString& Formats)
{
	UGGenRunBeatsAction* Action = NewObject<UGGenRunBeatsAction>();
	Action->Type = TEXT("beats");
	Action->Init(Session, Kind, Inputs, Params, Formats, FString());
	return Action;
}

void UGGenRunBeatsAction::Succeed(const FGGenOutput& Output)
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

UGGenRunEmbeddingAction* UGGenRunEmbeddingAction::RunEmbedding(UGGenSession* Session, const FString& Kind,
                                                               const FString& Inputs, const FString& Params,
                                                               const FString& Formats)
{
	UGGenRunEmbeddingAction* Action = NewObject<UGGenRunEmbeddingAction>();
	Action->Type = TEXT("embedding");
	Action->Init(Session, Kind, Inputs, Params, Formats, FString());
	return Action;
}

void UGGenRunEmbeddingAction::Succeed(const FGGenOutput& Output)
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

UGGenRunDetectionsAction* UGGenRunDetectionsAction::RunDetections(UGGenSession* Session, const FString& Kind,
                                                                  const FString& Inputs, const FString& Params,
                                                                  const FString& Formats)
{
	UGGenRunDetectionsAction* Action = NewObject<UGGenRunDetectionsAction>();
	Action->Type = TEXT("detections");
	Action->Init(Session, Kind, Inputs, Params, Formats, FString());
	return Action;
}

void UGGenRunDetectionsAction::Succeed(const FGGenOutput& Output)
{
	FGGenError Error;
	const FGGenDetections Detections = UGGenOutputs::ToDetections(Output, Error);
	if (Error.Code.IsEmpty())
	{
		OnSucceeded.Broadcast(Detections, Output);
	}
	else
	{
		Fail(Error);
	}
}

UGGenRunShotsAction* UGGenRunShotsAction::RunShots(UGGenSession* Session, const FString& Kind, const FString& Inputs,
                                                   const FString& Params, const FString& Formats)
{
	UGGenRunShotsAction* Action = NewObject<UGGenRunShotsAction>();
	Action->Type = TEXT("shots");
	Action->Init(Session, Kind, Inputs, Params, Formats, FString());
	return Action;
}

void UGGenRunShotsAction::Succeed(const FGGenOutput& Output)
{
	FGGenError Error;
	const FGGenShots Shots = UGGenOutputs::ToShots(Output, Error);
	if (Error.Code.IsEmpty())
	{
		OnSucceeded.Broadcast(Shots, Output);
	}
	else
	{
		Fail(Error);
	}
}

UGGenRunTracksAction* UGGenRunTracksAction::RunTracks(UGGenSession* Session, const FString& Kind, const FString& Inputs,
                                                      const FString& Params, const FString& Formats)
{
	UGGenRunTracksAction* Action = NewObject<UGGenRunTracksAction>();
	Action->Type = TEXT("tracks");
	Action->Init(Session, Kind, Inputs, Params, Formats, FString());
	return Action;
}

void UGGenRunTracksAction::Succeed(const FGGenOutput& Output)
{
	FGGenError Error;
	const FGGenTracks Tracks = UGGenOutputs::ToTracks(Output, Error);
	if (Error.Code.IsEmpty())
	{
		OnSucceeded.Broadcast(Tracks, Output);
	}
	else
	{
		Fail(Error);
	}
}

UGGenRunPosesAction* UGGenRunPosesAction::RunPoses(UGGenSession* Session, const FString& Kind, const FString& Inputs,
                                                   const FString& Params, const FString& Formats)
{
	UGGenRunPosesAction* Action = NewObject<UGGenRunPosesAction>();
	Action->Type = TEXT("poses");
	Action->Init(Session, Kind, Inputs, Params, Formats, FString());
	return Action;
}

void UGGenRunPosesAction::Succeed(const FGGenOutput& Output)
{
	FGGenError Error;
	const FGGenPoses Poses = UGGenOutputs::ToPoses(Output, Error);
	if (Error.Code.IsEmpty())
	{
		OnSucceeded.Broadcast(Poses, Output);
	}
	else
	{
		Fail(Error);
	}
}

UGGenRunFacesAction* UGGenRunFacesAction::RunFaces(UGGenSession* Session, const FString& Kind, const FString& Inputs,
                                                   const FString& Params, const FString& Formats)
{
	UGGenRunFacesAction* Action = NewObject<UGGenRunFacesAction>();
	Action->Type = TEXT("faces");
	Action->Init(Session, Kind, Inputs, Params, Formats, FString());
	return Action;
}

void UGGenRunFacesAction::Succeed(const FGGenOutput& Output)
{
	FGGenError Error;
	const FGGenFaces Faces = UGGenOutputs::ToFaces(Output, Error);
	if (Error.Code.IsEmpty())
	{
		OnSucceeded.Broadcast(Faces, Output);
	}
	else
	{
		Fail(Error);
	}
}

UGGenRunCaptionAction* UGGenRunCaptionAction::RunCaption(UGGenSession* Session, const FString& Kind,
                                                         const FString& Inputs, const FString& Params,
                                                         const FString& Formats)
{
	UGGenRunCaptionAction* Action = NewObject<UGGenRunCaptionAction>();
	Action->Type = TEXT("caption");
	Action->Init(Session, Kind, Inputs, Params, Formats, FString());
	return Action;
}

void UGGenRunCaptionAction::Succeed(const FGGenOutput& Output)
{
	FGGenError Error;
	const FGGenCaption Caption = UGGenOutputs::ToCaption(Output, Error);
	if (Error.Code.IsEmpty())
	{
		OnSucceeded.Broadcast(Caption, Output);
	}
	else
	{
		Fail(Error);
	}
}

UGGenRunClassesAction* UGGenRunClassesAction::RunClasses(UGGenSession* Session, const FString& Kind,
                                                         const FString& Inputs, const FString& Params,
                                                         const FString& Formats)
{
	UGGenRunClassesAction* Action = NewObject<UGGenRunClassesAction>();
	Action->Type = TEXT("classes");
	Action->Init(Session, Kind, Inputs, Params, Formats, FString());
	return Action;
}

void UGGenRunClassesAction::Succeed(const FGGenOutput& Output)
{
	FGGenError Error;
	const FGGenClasses Classes = UGGenOutputs::ToClasses(Output, Error);
	if (Error.Code.IsEmpty())
	{
		OnSucceeded.Broadcast(Classes, Output);
	}
	else
	{
		Fail(Error);
	}
}

UGGenRunTrajectoriesAction* UGGenRunTrajectoriesAction::RunTrajectories(UGGenSession* Session, const FString& Kind,
                                                                        const FString& Inputs, const FString& Params,
                                                                        const FString& Formats)
{
	UGGenRunTrajectoriesAction* Action = NewObject<UGGenRunTrajectoriesAction>();
	Action->Type = TEXT("trajectories");
	Action->Init(Session, Kind, Inputs, Params, Formats, FString());
	return Action;
}

void UGGenRunTrajectoriesAction::Succeed(const FGGenOutput& Output)
{
	FGGenError Error;
	const FGGenTrajectories Trajectories = UGGenOutputs::ToTrajectories(Output, Error);
	if (Error.Code.IsEmpty())
	{
		OnSucceeded.Broadcast(Trajectories, Output);
	}
	else
	{
		Fail(Error);
	}
}

UGGenRunCamerasAction* UGGenRunCamerasAction::RunCameras(UGGenSession* Session, const FString& Kind,
                                                         const FString& Inputs, const FString& Params,
                                                         const FString& Formats)
{
	UGGenRunCamerasAction* Action = NewObject<UGGenRunCamerasAction>();
	Action->Type = TEXT("cameras");
	Action->Init(Session, Kind, Inputs, Params, Formats, FString());
	return Action;
}

void UGGenRunCamerasAction::Succeed(const FGGenOutput& Output)
{
	FGGenError Error;
	const FGGenCameras Cameras = UGGenOutputs::ToCameras(Output, Error);
	if (Error.Code.IsEmpty())
	{
		OnSucceeded.Broadcast(Cameras, Output);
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
