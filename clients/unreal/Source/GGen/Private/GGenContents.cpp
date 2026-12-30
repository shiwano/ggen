// Generated from openapi.json by Scripts/generate.py.
// clang-format off
#include "GGenContents.h"

#include "GGenReadContent.h"

using namespace GGenDetail;

static void ConvertContent(const ggen::Beats& From, FGGenBeats& To)
{
	ConvertContent(From.beats, To.Beats);
	ConvertContent(From.downbeats, To.Downbeats);
}

static void ConvertContent(const ggen::Camera& From, FGGenCamera& To)
{
	ConvertContent(From.intrinsics, To.Intrinsics);
	ConvertContent(From.extrinsics, To.Extrinsics);
}

static void ConvertContent(const ggen::Cameras& From, FGGenCameras& To)
{
	ConvertContent(From.fps, To.Fps);
	ConvertContent(From.cameras, To.Cameras);
}

static void ConvertContent(const ggen::Caption& From, FGGenCaption& To)
{
	ConvertContent(From.text, To.Text);
}

static void ConvertContent(const ggen::ClassScore& From, FGGenClassScore& To)
{
	ConvertContent(From.label, To.Label);
	ConvertContent(From.score, To.Score);
}

static void ConvertContent(const ggen::Classes& From, FGGenClasses& To)
{
	ConvertContent(From.classes, To.Classes);
}

static void ConvertContent(const ggen::Box& From, FGGenBox& To)
{
	ConvertContent(From.x0, To.X0);
	ConvertContent(From.y0, To.Y0);
	ConvertContent(From.x1, To.X1);
	ConvertContent(From.y1, To.Y1);
}

static void ConvertContent(const ggen::Detection& From, FGGenDetection& To)
{
	ConvertContent(From.box, To.Box);
	ConvertContent(From.label, To.Label);
	ConvertContent(From.score, To.Score);
}

static void ConvertContent(const ggen::Detections& From, FGGenDetections& To)
{
	ConvertContent(From.detections, To.Detections);
}

static void ConvertContent(const ggen::Embedding& From, FGGenEmbedding& To)
{
	ConvertContent(From.vector, To.Vector);
}

static void ConvertContent(const ggen::Landmark& From, FGGenLandmark& To)
{
	ConvertContent(From.x, To.X);
	ConvertContent(From.y, To.Y);
}

static void ConvertContent(const ggen::Face& From, FGGenFace& To)
{
	ConvertContent(From.box, To.Box);
	ConvertContent(From.landmarks, To.Landmarks);
	ConvertContent(From.score, To.Score);
}

static void ConvertContent(const ggen::Faces& From, FGGenFaces& To)
{
	ConvertContent(From.faces, To.Faces);
}

static void ConvertContent(const ggen::Intrinsics& From, FGGenIntrinsics& To)
{
	ConvertContent(From.matrix, To.Matrix);
}

static void ConvertContent(const ggen::Keypoint& From, FGGenKeypoint& To)
{
	ConvertContent(From.x, To.X);
	ConvertContent(From.y, To.Y);
	ConvertContent(From.score, To.Score);
}

static void ConvertContent(const ggen::Pose& From, FGGenPose& To)
{
	ConvertContent(From.keypoints, To.Keypoints);
}

static void ConvertContent(const ggen::Poses& From, FGGenPoses& To)
{
	ConvertContent(From.poses, To.Poses);
}

static void ConvertContent(const ggen::Shot& From, FGGenShot& To)
{
	ConvertContent(From.start, To.Start);
	ConvertContent(From.end, To.End);
}

static void ConvertContent(const ggen::Shots& From, FGGenShots& To)
{
	ConvertContent(From.fps, To.Fps);
	ConvertContent(From.shots, To.Shots);
}

static void ConvertContent(const ggen::TrackedBox& From, FGGenTrackedBox& To)
{
	ConvertContent(From.frame, To.Frame);
	ConvertContent(From.score, To.Score);
	ConvertContent(From.box, To.Box);
}

static void ConvertContent(const ggen::ObjectTrack& From, FGGenObjectTrack& To)
{
	ConvertContent(From.id, To.Id);
	ConvertContent(From.label, To.Label);
	ConvertContent(From.boxes, To.Boxes);
}

static void ConvertContent(const ggen::Tracks& From, FGGenTracks& To)
{
	ConvertContent(From.fps, To.Fps);
	ConvertContent(From.tracks, To.Tracks);
}

static void ConvertContent(const ggen::TrackedPoint& From, FGGenTrackedPoint& To)
{
	ConvertContent(From.x, To.X);
	ConvertContent(From.y, To.Y);
	ConvertContent(From.visible, To.bVisible);
}

static void ConvertContent(const ggen::Trajectory& From, FGGenTrajectory& To)
{
	ConvertContent(From.positions, To.Positions);
}

static void ConvertContent(const ggen::Trajectories& From, FGGenTrajectories& To)
{
	ConvertContent(From.fps, To.Fps);
	ConvertContent(From.trajectories, To.Trajectories);
}

static void ConvertContent(const ggen::TranscriptSpan& From, FGGenTranscriptSpan& To)
{
	ConvertContent(From.text, To.Text);
	ConvertContent(From.start, To.Start);
	ConvertContent(From.end, To.End);
	ConvertContent(From.speaker, To.Speaker);
}

static void ConvertContent(const ggen::Transcript& From, FGGenTranscript& To)
{
	ConvertContent(From.text, To.Text);
	ConvertContent(From.language, To.Language);
	ConvertContent(From.spans, To.Spans);
}

FGGenBeats UGGenContents::ToBeats(const FGGenOutput& Beats, FGGenError& Error)
{
	return ReadContent<ggen::Beats, FGGenBeats>(Beats, TEXT("beats"), TEXT(" is not a beats output"), Error);
}

FGGenCameras UGGenContents::ToCameras(const FGGenOutput& Cameras, FGGenError& Error)
{
	return ReadContent<ggen::Cameras, FGGenCameras>(Cameras, TEXT("cameras"), TEXT(" is not a cameras output"), Error);
}

FGGenCaption UGGenContents::ToCaption(const FGGenOutput& Caption, FGGenError& Error)
{
	return ReadContent<ggen::Caption, FGGenCaption>(Caption, TEXT("caption"), TEXT(" is not a caption output"), Error);
}

FGGenClasses UGGenContents::ToClasses(const FGGenOutput& Classes, FGGenError& Error)
{
	return ReadContent<ggen::Classes, FGGenClasses>(Classes, TEXT("classes"), TEXT(" is not a classes output"), Error);
}

FGGenDetections UGGenContents::ToDetections(const FGGenOutput& Detections, FGGenError& Error)
{
	return ReadContent<ggen::Detections, FGGenDetections>(Detections, TEXT("detections"), TEXT(" is not a detections output"), Error);
}

FGGenEmbedding UGGenContents::ToEmbedding(const FGGenOutput& Embedding, FGGenError& Error)
{
	return ReadContent<ggen::Embedding, FGGenEmbedding>(Embedding, TEXT("embedding"), TEXT(" is not an embedding output"), Error);
}

FGGenFaces UGGenContents::ToFaces(const FGGenOutput& Faces, FGGenError& Error)
{
	return ReadContent<ggen::Faces, FGGenFaces>(Faces, TEXT("faces"), TEXT(" is not a faces output"), Error);
}

FGGenIntrinsics UGGenContents::ToIntrinsics(const FGGenOutput& Intrinsics, FGGenError& Error)
{
	return ReadContent<ggen::Intrinsics, FGGenIntrinsics>(Intrinsics, TEXT("intrinsics"), TEXT(" is not an intrinsics output"), Error);
}

FGGenPoses UGGenContents::ToPoses(const FGGenOutput& Poses, FGGenError& Error)
{
	return ReadContent<ggen::Poses, FGGenPoses>(Poses, TEXT("poses"), TEXT(" is not a poses output"), Error);
}

FGGenShots UGGenContents::ToShots(const FGGenOutput& Shots, FGGenError& Error)
{
	return ReadContent<ggen::Shots, FGGenShots>(Shots, TEXT("shots"), TEXT(" is not a shots output"), Error);
}

FGGenTracks UGGenContents::ToTracks(const FGGenOutput& Tracks, FGGenError& Error)
{
	return ReadContent<ggen::Tracks, FGGenTracks>(Tracks, TEXT("tracks"), TEXT(" is not a tracks output"), Error);
}

FGGenTrajectories UGGenContents::ToTrajectories(const FGGenOutput& Trajectories, FGGenError& Error)
{
	return ReadContent<ggen::Trajectories, FGGenTrajectories>(Trajectories, TEXT("trajectories"), TEXT(" is not a trajectories output"), Error);
}

FGGenTranscript UGGenContents::ToTranscript(const FGGenOutput& Transcript, FGGenError& Error)
{
	return ReadContent<ggen::Transcript, FGGenTranscript>(Transcript, TEXT("transcript"), TEXT(" is not a transcript output"), Error);
}
