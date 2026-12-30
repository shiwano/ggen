// Generated from openapi.json by Scripts/generate.py.
// clang-format off
#include "GGenContentActions.h"

#include "GGenContents.h"

UGGenRunBeatsAction* UGGenRunBeatsAction::RunBeats(UGGenSession* Session, const FString& Kind, const FString& Inputs, const FString& Formats)
{
	UGGenRunBeatsAction* Action = NewObject<UGGenRunBeatsAction>();
	Action->Type = TEXT("beats");
	Action->Init(Session, Kind, Inputs, Formats, FString());
	return Action;
}

void UGGenRunBeatsAction::Succeed(const FGGenOutput& Output)
{
	FGGenError Error;
	const FGGenBeats Content = UGGenContents::ToBeats(Output, Error);
	if (Error.Code.IsEmpty())
	{
		OnSucceeded.Broadcast(Content, Output);
	}
	else
	{
		Fail(Error);
	}
}

UGGenRunCamerasAction* UGGenRunCamerasAction::RunCameras(UGGenSession* Session, const FString& Kind, const FString& Inputs, const FString& Formats)
{
	UGGenRunCamerasAction* Action = NewObject<UGGenRunCamerasAction>();
	Action->Type = TEXT("cameras");
	Action->Init(Session, Kind, Inputs, Formats, FString());
	return Action;
}

void UGGenRunCamerasAction::Succeed(const FGGenOutput& Output)
{
	FGGenError Error;
	const FGGenCameras Content = UGGenContents::ToCameras(Output, Error);
	if (Error.Code.IsEmpty())
	{
		OnSucceeded.Broadcast(Content, Output);
	}
	else
	{
		Fail(Error);
	}
}

UGGenRunCaptionAction* UGGenRunCaptionAction::RunCaption(UGGenSession* Session, const FString& Kind, const FString& Inputs, const FString& Formats)
{
	UGGenRunCaptionAction* Action = NewObject<UGGenRunCaptionAction>();
	Action->Type = TEXT("caption");
	Action->Init(Session, Kind, Inputs, Formats, FString());
	return Action;
}

void UGGenRunCaptionAction::Succeed(const FGGenOutput& Output)
{
	FGGenError Error;
	const FGGenCaption Content = UGGenContents::ToCaption(Output, Error);
	if (Error.Code.IsEmpty())
	{
		OnSucceeded.Broadcast(Content, Output);
	}
	else
	{
		Fail(Error);
	}
}

UGGenRunClassesAction* UGGenRunClassesAction::RunClasses(UGGenSession* Session, const FString& Kind, const FString& Inputs, const FString& Formats)
{
	UGGenRunClassesAction* Action = NewObject<UGGenRunClassesAction>();
	Action->Type = TEXT("classes");
	Action->Init(Session, Kind, Inputs, Formats, FString());
	return Action;
}

void UGGenRunClassesAction::Succeed(const FGGenOutput& Output)
{
	FGGenError Error;
	const FGGenClasses Content = UGGenContents::ToClasses(Output, Error);
	if (Error.Code.IsEmpty())
	{
		OnSucceeded.Broadcast(Content, Output);
	}
	else
	{
		Fail(Error);
	}
}

UGGenRunDetectionsAction* UGGenRunDetectionsAction::RunDetections(UGGenSession* Session, const FString& Kind, const FString& Inputs, const FString& Formats)
{
	UGGenRunDetectionsAction* Action = NewObject<UGGenRunDetectionsAction>();
	Action->Type = TEXT("detections");
	Action->Init(Session, Kind, Inputs, Formats, FString());
	return Action;
}

void UGGenRunDetectionsAction::Succeed(const FGGenOutput& Output)
{
	FGGenError Error;
	const FGGenDetections Content = UGGenContents::ToDetections(Output, Error);
	if (Error.Code.IsEmpty())
	{
		OnSucceeded.Broadcast(Content, Output);
	}
	else
	{
		Fail(Error);
	}
}

UGGenRunEmbeddingAction* UGGenRunEmbeddingAction::RunEmbedding(UGGenSession* Session, const FString& Kind, const FString& Inputs, const FString& Formats)
{
	UGGenRunEmbeddingAction* Action = NewObject<UGGenRunEmbeddingAction>();
	Action->Type = TEXT("embedding");
	Action->Init(Session, Kind, Inputs, Formats, FString());
	return Action;
}

void UGGenRunEmbeddingAction::Succeed(const FGGenOutput& Output)
{
	FGGenError Error;
	const FGGenEmbedding Content = UGGenContents::ToEmbedding(Output, Error);
	if (Error.Code.IsEmpty())
	{
		OnSucceeded.Broadcast(Content, Output);
	}
	else
	{
		Fail(Error);
	}
}

UGGenRunFacesAction* UGGenRunFacesAction::RunFaces(UGGenSession* Session, const FString& Kind, const FString& Inputs, const FString& Formats)
{
	UGGenRunFacesAction* Action = NewObject<UGGenRunFacesAction>();
	Action->Type = TEXT("faces");
	Action->Init(Session, Kind, Inputs, Formats, FString());
	return Action;
}

void UGGenRunFacesAction::Succeed(const FGGenOutput& Output)
{
	FGGenError Error;
	const FGGenFaces Content = UGGenContents::ToFaces(Output, Error);
	if (Error.Code.IsEmpty())
	{
		OnSucceeded.Broadcast(Content, Output);
	}
	else
	{
		Fail(Error);
	}
}

UGGenRunIntrinsicsAction* UGGenRunIntrinsicsAction::RunIntrinsics(UGGenSession* Session, const FString& Kind, const FString& Inputs, const FString& Formats)
{
	UGGenRunIntrinsicsAction* Action = NewObject<UGGenRunIntrinsicsAction>();
	Action->Type = TEXT("intrinsics");
	Action->Init(Session, Kind, Inputs, Formats, FString());
	return Action;
}

void UGGenRunIntrinsicsAction::Succeed(const FGGenOutput& Output)
{
	FGGenError Error;
	const FGGenIntrinsics Content = UGGenContents::ToIntrinsics(Output, Error);
	if (Error.Code.IsEmpty())
	{
		OnSucceeded.Broadcast(Content, Output);
	}
	else
	{
		Fail(Error);
	}
}

UGGenRunPosesAction* UGGenRunPosesAction::RunPoses(UGGenSession* Session, const FString& Kind, const FString& Inputs, const FString& Formats)
{
	UGGenRunPosesAction* Action = NewObject<UGGenRunPosesAction>();
	Action->Type = TEXT("poses");
	Action->Init(Session, Kind, Inputs, Formats, FString());
	return Action;
}

void UGGenRunPosesAction::Succeed(const FGGenOutput& Output)
{
	FGGenError Error;
	const FGGenPoses Content = UGGenContents::ToPoses(Output, Error);
	if (Error.Code.IsEmpty())
	{
		OnSucceeded.Broadcast(Content, Output);
	}
	else
	{
		Fail(Error);
	}
}

UGGenRunShotsAction* UGGenRunShotsAction::RunShots(UGGenSession* Session, const FString& Kind, const FString& Inputs, const FString& Formats)
{
	UGGenRunShotsAction* Action = NewObject<UGGenRunShotsAction>();
	Action->Type = TEXT("shots");
	Action->Init(Session, Kind, Inputs, Formats, FString());
	return Action;
}

void UGGenRunShotsAction::Succeed(const FGGenOutput& Output)
{
	FGGenError Error;
	const FGGenShots Content = UGGenContents::ToShots(Output, Error);
	if (Error.Code.IsEmpty())
	{
		OnSucceeded.Broadcast(Content, Output);
	}
	else
	{
		Fail(Error);
	}
}

UGGenRunTracksAction* UGGenRunTracksAction::RunTracks(UGGenSession* Session, const FString& Kind, const FString& Inputs, const FString& Formats)
{
	UGGenRunTracksAction* Action = NewObject<UGGenRunTracksAction>();
	Action->Type = TEXT("tracks");
	Action->Init(Session, Kind, Inputs, Formats, FString());
	return Action;
}

void UGGenRunTracksAction::Succeed(const FGGenOutput& Output)
{
	FGGenError Error;
	const FGGenTracks Content = UGGenContents::ToTracks(Output, Error);
	if (Error.Code.IsEmpty())
	{
		OnSucceeded.Broadcast(Content, Output);
	}
	else
	{
		Fail(Error);
	}
}

UGGenRunTrajectoriesAction* UGGenRunTrajectoriesAction::RunTrajectories(UGGenSession* Session, const FString& Kind, const FString& Inputs, const FString& Formats)
{
	UGGenRunTrajectoriesAction* Action = NewObject<UGGenRunTrajectoriesAction>();
	Action->Type = TEXT("trajectories");
	Action->Init(Session, Kind, Inputs, Formats, FString());
	return Action;
}

void UGGenRunTrajectoriesAction::Succeed(const FGGenOutput& Output)
{
	FGGenError Error;
	const FGGenTrajectories Content = UGGenContents::ToTrajectories(Output, Error);
	if (Error.Code.IsEmpty())
	{
		OnSucceeded.Broadcast(Content, Output);
	}
	else
	{
		Fail(Error);
	}
}

UGGenRunTranscriptAction* UGGenRunTranscriptAction::RunTranscript(UGGenSession* Session, const FString& Kind, const FString& Inputs, const FString& Formats)
{
	UGGenRunTranscriptAction* Action = NewObject<UGGenRunTranscriptAction>();
	Action->Type = TEXT("transcript");
	Action->Init(Session, Kind, Inputs, Formats, FString());
	return Action;
}

void UGGenRunTranscriptAction::Succeed(const FGGenOutput& Output)
{
	FGGenError Error;
	const FGGenTranscript Content = UGGenContents::ToTranscript(Output, Error);
	if (Error.Code.IsEmpty())
	{
		OnSucceeded.Broadcast(Content, Output);
	}
	else
	{
		Fail(Error);
	}
}
