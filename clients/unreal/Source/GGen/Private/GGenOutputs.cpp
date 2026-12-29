#include "GGenOutputs.h"

#include "Audio.h"
#include "Engine/Texture2D.h"
#include "FileMediaSource.h"
#include "GGenClient.h"
#include "GGenSoundWave.h"
#include "HAL/FileManager.h"
#include "ImageUtils.h"
#include "Misc/FileHelper.h"
#include "UObject/Package.h"

using namespace GGenDetail;

namespace
{
/** The file of the output as it is now, after a save through any copy of it. */
bool CurrentPath(const FGGenOutput& Output, int32 Item, FString& Path, FGGenError& Error)
{
	if (!Output.Handle)
	{
		Path = Item < 0 ? Output.Path : Output.Images[Item];
		return true;
	}
	try
	{
		const ggen::Output& Source = Output.Handle->Output;
		Path = FromPath(Item < 0 ? Source.file() : Source.items.at(static_cast<std::size_t>(Item)).file());
		return true;
	}
	catch (...)
	{
		Error = CurrentError();
		return false;
	}
}

UTexture2D* LoadTexture(const FString& Path, FGGenError& Error)
{
	UTexture2D* Texture = FImageUtils::ImportFileAsTexture2D(Path);
	if (!Texture)
	{
		Error = NewError(TEXT("INTERNAL"), Path + TEXT(": not an image the engine decodes"));
	}
	return Texture;
}
} // namespace

UTexture2D* UGGenOutputs::ToTexture2D(const FGGenOutput& Image, FGGenError& Error)
{
	if (Image.Type != TEXT("image"))
	{
		Error = NewError(TEXT("INPUT_INVALID"), Image.Name + TEXT(" is not an image output"));
		return nullptr;
	}
	FString Path;
	return CurrentPath(Image, -1, Path, Error) ? LoadTexture(Path, Error) : nullptr;
}

TArray<UTexture2D*> UGGenOutputs::ToTexture2DArray(const FGGenOutput& Images, FGGenError& Error)
{
	TArray<UTexture2D*> Textures;
	if (Images.Type != TEXT("images"))
	{
		Error = NewError(TEXT("INPUT_INVALID"), Images.Name + TEXT(" is not an images output"));
		return Textures;
	}
	for (int32 Index = 0; Index < Images.Images.Num(); ++Index)
	{
		FString Path;
		UTexture2D* Texture = CurrentPath(Images, Index, Path, Error) ? LoadTexture(Path, Error) : nullptr;
		if (!Texture)
		{
			return TArray<UTexture2D*>();
		}
		Textures.Add(Texture);
	}
	return Textures;
}

USoundWave* UGGenOutputs::ToSoundWave(const FGGenOutput& Audio, FGGenError& Error)
{
	if (Audio.Type != TEXT("audio") || Audio.MediaType != TEXT("audio/wav"))
	{
		Error = NewError(TEXT("INPUT_INVALID"), Audio.Name + TEXT(" is not a WAV audio output"));
		return nullptr;
	}
	FString Path;
	TArray<uint8> Bytes;
	if (!CurrentPath(Audio, -1, Path, Error))
	{
		return nullptr;
	}
	if (!FFileHelper::LoadFileToArray(Bytes, *Path))
	{
		Error = NewError(TEXT("INTERNAL"), Path + TEXT(": cannot read the file"));
		return nullptr;
	}
	FWaveModInfo Wave;
	FString Reason;
	if (!Wave.ReadWaveInfo(Bytes.GetData(), Bytes.Num(), &Reason) || *Wave.pBitsPerSample != 16 || *Wave.pChannels == 0)
	{
		Error = NewError(TEXT("INTERNAL"), Path + TEXT(": not a 16-bit PCM WAV ") + Reason);
		return nullptr;
	}
	const uint32 SampleRate = *Wave.pSamplesPerSec;
	const int32 Channels = *Wave.pChannels;
	const int32 Count = static_cast<int32>(Wave.SampleDataSize / 2);
	TArray<float> Samples;
	Samples.SetNumUninitialized(Count);
	for (int32 Index = 0; Index < Count; ++Index)
	{
		int16 Sample;
		FMemory::Memcpy(&Sample, Wave.SampleDataStart + Index * 2, 2);
		Samples[Index] = static_cast<float>(Sample) / 32768.0f;
	}
	UGGenSoundWave* Sound = NewObject<UGGenSoundWave>(GetTransientPackage());
	Sound->SetSampleRate(SampleRate);
	Sound->NumChannels = Channels;
	Sound->Duration = static_cast<float>(Count / Channels) / static_cast<float>(SampleRate);
	Sound->SoundGroup = SOUNDGROUP_Default;
	Sound->bLooping = false;
	Sound->SetSamples(MoveTemp(Samples));
	return Sound;
}

UFileMediaSource* UGGenOutputs::ToMediaSource(const FGGenOutput& Video, FGGenError& Error)
{
	FString Path;
	if (Video.Type != TEXT("video"))
	{
		Error = NewError(TEXT("INPUT_INVALID"), Video.Name + TEXT(" is not a video output"));
		return nullptr;
	}
	if (!CurrentPath(Video, -1, Path, Error))
	{
		return nullptr;
	}
	if (!IFileManager::Get().FileExists(*Path))
	{
		Error = NewError(TEXT("INTERNAL"), Path + TEXT(": the file does not exist"));
		return nullptr;
	}
	UFileMediaSource* Source = NewObject<UFileMediaSource>(GetTransientPackage());
	Source->SetFilePath(Path);
	return Source;
}

FGGenTranscript UGGenOutputs::ToTranscript(const FGGenOutput& Transcript, FGGenError& Error)
{
	FGGenTranscript Result;
	if (Transcript.Type != TEXT("transcript"))
	{
		Error = NewError(TEXT("INPUT_INVALID"), Transcript.Name + TEXT(" is not a transcript output"));
		return Result;
	}
	FString Path;
	if (!CurrentPath(Transcript, -1, Path, Error))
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
		const ggen::Transcript Source = ggen::json::parse(In).get<ggen::Transcript>();
		Result.Text = FromUtf8(Source.text);
		Result.Language = FromUtf8(Source.language.value_or(std::string()));
		for (const ggen::TranscriptSpan& Span : Source.spans)
		{
			FGGenTranscriptSpan Added;
			Added.Text = FromUtf8(Span.text);
			Added.Start = Span.start;
			Added.End = Span.end;
			Added.Speaker = FromUtf8(Span.speaker.value_or(std::string()));
			Result.Spans.Add(MoveTemp(Added));
		}
		return Result;
	}
	catch (...)
	{
		Error = CurrentError();
		return FGGenTranscript();
	}
}

FGGenBeats UGGenOutputs::ToBeats(const FGGenOutput& Beats, FGGenError& Error)
{
	FGGenBeats Result;
	if (Beats.Type != TEXT("beats"))
	{
		Error = NewError(TEXT("INPUT_INVALID"), Beats.Name + TEXT(" is not a beats output"));
		return Result;
	}
	FString Path;
	if (!CurrentPath(Beats, -1, Path, Error))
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
		const ggen::Beats Source = ggen::json::parse(In).get<ggen::Beats>();
		for (const double Beat : Source.beats)
		{
			Result.Beats.Add(Beat);
		}
		for (const double Downbeat : Source.downbeats)
		{
			Result.Downbeats.Add(Downbeat);
		}
		return Result;
	}
	catch (...)
	{
		Error = CurrentError();
		return FGGenBeats();
	}
}

FGGenIntrinsics UGGenOutputs::ToIntrinsics(const FGGenOutput& Intrinsics, FGGenError& Error)
{
	FGGenIntrinsics Result;
	if (Intrinsics.Type != TEXT("intrinsics"))
	{
		Error = NewError(TEXT("INPUT_INVALID"), Intrinsics.Name + TEXT(" is not an intrinsics output"));
		return Result;
	}
	FString Path;
	if (!CurrentPath(Intrinsics, -1, Path, Error))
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
		const ggen::Intrinsics Source = ggen::json::parse(In).get<ggen::Intrinsics>();
		for (const auto& Row : Source.matrix)
		{
			for (const double Value : Row)
			{
				Result.Matrix.Add(Value);
			}
		}
		return Result;
	}
	catch (...)
	{
		Error = CurrentError();
		return FGGenIntrinsics();
	}
}

FGGenEmbedding UGGenOutputs::ToEmbedding(const FGGenOutput& Embedding, FGGenError& Error)
{
	FGGenEmbedding Result;
	if (Embedding.Type != TEXT("embedding"))
	{
		Error = NewError(TEXT("INPUT_INVALID"), Embedding.Name + TEXT(" is not an embedding output"));
		return Result;
	}
	FString Path;
	if (!CurrentPath(Embedding, -1, Path, Error))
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
		const ggen::Embedding Source = ggen::json::parse(In).get<ggen::Embedding>();
		for (const double Value : Source.vector)
		{
			Result.Vector.Add(Value);
		}
		return Result;
	}
	catch (...)
	{
		Error = CurrentError();
		return FGGenEmbedding();
	}
}

FGGenDetections UGGenOutputs::ToDetections(const FGGenOutput& Detections, FGGenError& Error)
{
	FGGenDetections Result;
	if (Detections.Type != TEXT("detections"))
	{
		Error = NewError(TEXT("INPUT_INVALID"), Detections.Name + TEXT(" is not a detections output"));
		return Result;
	}
	FString Path;
	if (!CurrentPath(Detections, -1, Path, Error))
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
		const ggen::Detections Source = ggen::json::parse(In).get<ggen::Detections>();
		for (const ggen::Detection& From : Source.detections)
		{
			FGGenDetection Added;
			Added.Box.X0 = From.box.x0;
			Added.Box.Y0 = From.box.y0;
			Added.Box.X1 = From.box.x1;
			Added.Box.Y1 = From.box.y1;
			Added.Label = FromUtf8(From.label);
			Added.Score = From.score;
			Result.Detections.Add(MoveTemp(Added));
		}
		return Result;
	}
	catch (...)
	{
		Error = CurrentError();
		return FGGenDetections();
	}
}

FGGenShots UGGenOutputs::ToShots(const FGGenOutput& Shots, FGGenError& Error)
{
	FGGenShots Result;
	if (Shots.Type != TEXT("shots"))
	{
		Error = NewError(TEXT("INPUT_INVALID"), Shots.Name + TEXT(" is not a shots output"));
		return Result;
	}
	FString Path;
	if (!CurrentPath(Shots, -1, Path, Error))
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
		const ggen::Shots Source = ggen::json::parse(In).get<ggen::Shots>();
		Result.Fps = Source.fps;
		for (const ggen::Shot& From : Source.shots)
		{
			FGGenShot Added;
			Added.Start = From.start;
			Added.End = From.end;
			Result.Shots.Add(Added);
		}
		return Result;
	}
	catch (...)
	{
		Error = CurrentError();
		return FGGenShots();
	}
}

FGGenTracks UGGenOutputs::ToTracks(const FGGenOutput& Tracks, FGGenError& Error)
{
	FGGenTracks Result;
	if (Tracks.Type != TEXT("tracks"))
	{
		Error = NewError(TEXT("INPUT_INVALID"), Tracks.Name + TEXT(" is not a tracks output"));
		return Result;
	}
	FString Path;
	if (!CurrentPath(Tracks, -1, Path, Error))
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
		const ggen::Tracks Source = ggen::json::parse(In).get<ggen::Tracks>();
		Result.Fps = Source.fps;
		for (const ggen::ObjectTrack& From : Source.tracks)
		{
			FGGenObjectTrack Added;
			Added.Id = From.id;
			Added.Label = FromUtf8(From.label);
			for (const ggen::TrackedBox& Tracked : From.boxes)
			{
				FGGenTrackedBox Box;
				Box.Frame = Tracked.frame;
				Box.Score = Tracked.score;
				Box.Box.X0 = Tracked.box.x0;
				Box.Box.Y0 = Tracked.box.y0;
				Box.Box.X1 = Tracked.box.x1;
				Box.Box.Y1 = Tracked.box.y1;
				Added.Boxes.Add(Box);
			}
			Result.Tracks.Add(MoveTemp(Added));
		}
		return Result;
	}
	catch (...)
	{
		Error = CurrentError();
		return FGGenTracks();
	}
}

FGGenPoses UGGenOutputs::ToPoses(const FGGenOutput& Poses, FGGenError& Error)
{
	FGGenPoses Result;
	if (Poses.Type != TEXT("poses"))
	{
		Error = NewError(TEXT("INPUT_INVALID"), Poses.Name + TEXT(" is not a poses output"));
		return Result;
	}
	FString Path;
	if (!CurrentPath(Poses, -1, Path, Error))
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
		const ggen::Poses Source = ggen::json::parse(In).get<ggen::Poses>();
		for (const ggen::Pose& Person : Source.poses)
		{
			FGGenPose Pose;
			for (const ggen::Keypoint& Point : Person.keypoints)
			{
				FGGenKeypoint Keypoint;
				Keypoint.X = Point.x;
				Keypoint.Y = Point.y;
				Keypoint.Score = Point.score;
				Pose.Keypoints.Add(Keypoint);
			}
			Result.Poses.Add(MoveTemp(Pose));
		}
		return Result;
	}
	catch (...)
	{
		Error = CurrentError();
		return FGGenPoses();
	}
}

FGGenFaces UGGenOutputs::ToFaces(const FGGenOutput& Faces, FGGenError& Error)
{
	FGGenFaces Result;
	if (Faces.Type != TEXT("faces"))
	{
		Error = NewError(TEXT("INPUT_INVALID"), Faces.Name + TEXT(" is not a faces output"));
		return Result;
	}
	FString Path;
	if (!CurrentPath(Faces, -1, Path, Error))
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
		const ggen::Faces Source = ggen::json::parse(In).get<ggen::Faces>();
		for (const ggen::Face& From : Source.faces)
		{
			FGGenFace Added;
			Added.Box.X0 = From.box.x0;
			Added.Box.Y0 = From.box.y0;
			Added.Box.X1 = From.box.x1;
			Added.Box.Y1 = From.box.y1;
			for (const ggen::Landmark& Point : From.landmarks)
			{
				FGGenLandmark Landmark;
				Landmark.X = Point.x;
				Landmark.Y = Point.y;
				Added.Landmarks.Add(Landmark);
			}
			Added.Score = From.score;
			Result.Faces.Add(MoveTemp(Added));
		}
		return Result;
	}
	catch (...)
	{
		Error = CurrentError();
		return FGGenFaces();
	}
}

FGGenCaption UGGenOutputs::ToCaption(const FGGenOutput& Caption, FGGenError& Error)
{
	FGGenCaption Result;
	if (Caption.Type != TEXT("caption"))
	{
		Error = NewError(TEXT("INPUT_INVALID"), Caption.Name + TEXT(" is not a caption output"));
		return Result;
	}
	FString Path;
	if (!CurrentPath(Caption, -1, Path, Error))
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
		const ggen::Caption Source = ggen::json::parse(In).get<ggen::Caption>();
		Result.Text = FromUtf8(Source.text);
		return Result;
	}
	catch (...)
	{
		Error = CurrentError();
		return FGGenCaption();
	}
}

FGGenClasses UGGenOutputs::ToClasses(const FGGenOutput& Classes, FGGenError& Error)
{
	FGGenClasses Result;
	if (Classes.Type != TEXT("classes"))
	{
		Error = NewError(TEXT("INPUT_INVALID"), Classes.Name + TEXT(" is not a classes output"));
		return Result;
	}
	FString Path;
	if (!CurrentPath(Classes, -1, Path, Error))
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
		const ggen::Classes Source = ggen::json::parse(In).get<ggen::Classes>();
		for (const ggen::ClassScore& From : Source.classes)
		{
			FGGenClassScore Added;
			Added.Label = FromUtf8(From.label);
			Added.Score = From.score;
			Result.Classes.Add(MoveTemp(Added));
		}
		return Result;
	}
	catch (...)
	{
		Error = CurrentError();
		return FGGenClasses();
	}
}

FGGenTrajectories UGGenOutputs::ToTrajectories(const FGGenOutput& Trajectories, FGGenError& Error)
{
	FGGenTrajectories Result;
	if (Trajectories.Type != TEXT("trajectories"))
	{
		Error = NewError(TEXT("INPUT_INVALID"), Trajectories.Name + TEXT(" is not a trajectories output"));
		return Result;
	}
	FString Path;
	if (!CurrentPath(Trajectories, -1, Path, Error))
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
		const ggen::Trajectories Source = ggen::json::parse(In).get<ggen::Trajectories>();
		Result.Fps = Source.fps;
		for (const ggen::Trajectory& From : Source.trajectories)
		{
			FGGenTrajectory Added;
			for (const ggen::TrackedPoint& Point : From.positions)
			{
				FGGenTrackedPoint Position;
				Position.X = Point.x;
				Position.Y = Point.y;
				Position.bVisible = Point.visible;
				Added.Positions.Add(Position);
			}
			Result.Trajectories.Add(MoveTemp(Added));
		}
		return Result;
	}
	catch (...)
	{
		Error = CurrentError();
		return FGGenTrajectories();
	}
}

FGGenCameras UGGenOutputs::ToCameras(const FGGenOutput& Cameras, FGGenError& Error)
{
	FGGenCameras Result;
	if (Cameras.Type != TEXT("cameras"))
	{
		Error = NewError(TEXT("INPUT_INVALID"), Cameras.Name + TEXT(" is not a cameras output"));
		return Result;
	}
	FString Path;
	if (!CurrentPath(Cameras, -1, Path, Error))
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
		const ggen::Cameras Source = ggen::json::parse(In).get<ggen::Cameras>();
		Result.Fps = Source.fps;
		for (const ggen::Camera& From : Source.cameras)
		{
			FGGenCamera Added;
			for (const auto& Row : From.intrinsics)
			{
				for (const double Value : Row)
				{
					Added.Intrinsics.Add(Value);
				}
			}
			for (const auto& Row : From.extrinsics)
			{
				for (const double Value : Row)
				{
					Added.Extrinsics.Add(Value);
				}
			}
			Result.Cameras.Add(MoveTemp(Added));
		}
		return Result;
	}
	catch (...)
	{
		Error = CurrentError();
		return FGGenCameras();
	}
}

bool UGGenOutputs::Save(FGGenOutput& Output, const FString& Path, FGGenError& Error)
{
	if (!Output.Handle || Output.Type == TEXT("images"))
	{
		Error = NewError(TEXT("INPUT_INVALID"), Output.Name + TEXT(" has no file to save"));
		return false;
	}
	try
	{
		Output.Path = FromPath(Output.Handle->Output.save(ToPath(Path)));
		return true;
	}
	catch (...)
	{
		Error = CurrentError();
		return false;
	}
}
