#include "Engine/Texture2D.h"
#include "FileMediaSource.h"
#include "GGenAsyncActions.h"
#include "GGenOutputs.h"
#include "GGenSession.h"
#include "GGenTestListener.h"
#include "HAL/FileManager.h"
#include "HAL/PlatformMisc.h"
#include "Misc/AutomationTest.h"
#include "Misc/Paths.h"
#include "Modules/ModuleManager.h"
#include "Sound/SoundWave.h"
#include "UObject/StrongObjectPtr.h"

IMPLEMENT_MODULE(FDefaultModuleImpl, GGenTests);

namespace
{
// The first open downloads the binary.
const FTimespan Timeout = FTimespan::FromMinutes(10);

const TCHAR* ImageKind = TEXT("krea2/image.generate");
const TCHAR* PosesKind = TEXT("rtmw/image.pose");
const TCHAR* FacesKind = TEXT("yunet/image.detect_face");
const TCHAR* CaptionKind = TEXT("git/image.caption");
const TCHAR* ClassesKind = TEXT("videomae/video.classify");
const TCHAR* TrajectoriesKind = TEXT("cotracker3/video.track_points");
const TCHAR* CamerasKind = TEXT("depth_anything3:video/video.reconstruct");
const TCHAR* ImageInputs = TEXT(R"({"prompt": "A white ceramic teapot.", "width": 256, "height": 320})");
const TCHAR* VideoKind = TEXT("ltx2/video.generate");
const TCHAR* VideoInputs = TEXT(R"({"prompt": "Rain.", "width": 64, "height": 32})");
const TCHAR* VideoParams = TEXT(R"({"length": 9, "fps": 24})");
const TCHAR* AudioKind = TEXT("stable_audio/audio.generate");
const TCHAR* AudioInputs = TEXT(R"({"prompt": "Rain."})");
const TCHAR* AudioParams = TEXT(R"({"duration": 0.5})");
const TCHAR* TranscriptKind = TEXT("qwen3_asr/audio.transcribe");
const TCHAR* BeatsKind = TEXT("beat_this/audio.beats");
const TCHAR* EstimateKind = TEXT("moge3/image.geometry");
const TCHAR* EmbeddingKind = TEXT("siglip2/image.embed");
const TCHAR* DetectionsKind = TEXT("rf_detr/image.detect");
const TCHAR* ShotsKind = TEXT("transnet2/video.shots");
const TCHAR* TracksKind = TEXT("rf_detr/video.track");

#if PLATFORM_MAC
const TCHAR* Backend = TEXT("metal");
#else
const TCHAR* Backend = TEXT("cpu");
#endif

FString TestDir()
{
	return FPlatformMisc::GetEnvironmentVariable(TEXT("GGEN_TEST_DIR"));
}

FGGenOptions FakeOptions()
{
	FGGenOptions Options;
	Options.BinaryDir = FPaths::Combine(TestDir(), TEXT("bin"));
	Options.ModelDirs.Add(FPaths::Combine(TestDir(), TEXT("models")));
	Options.Backend = Backend;
	Options.Engine = TEXT("fake");
	return Options;
}

FString ErrorText(const FGGenError& Error)
{
	return Error.Code + TEXT(": ") + Error.Message + (Error.Stderr.IsEmpty() ? FString() : TEXT("\n") + Error.Stderr);
}
} // namespace

BEGIN_DEFINE_SPEC(FGGenSpec, "GGen", EAutomationTestFlags::EditorContext | EAutomationTestFlags::ProductFilter)
TStrongObjectPtr<UGGenSession> Session;
TStrongObjectPtr<UGGenTestListener> Listener;

void ExpectResult(const FGGenRequest& Request, const FDoneDelegate& Done, TFunction<void(const FGGenResult&)> Check)
{
	Session->Run(Request,
	             [this, Done, Check = MoveTemp(Check)](UGGenSession::FRunResult&& Result)
	             {
		             if (Result.HasError())
		             {
			             AddError(ErrorText(Result.GetError()));
		             }
		             else
		             {
			             Check(Result.GetValue());
		             }
		             Done.Execute();
	             });
}

void ExpectError(const FGGenRequest& Request, const FDoneDelegate& Done, TFunction<void(const FGGenError&)> Check)
{
	Session->Run(Request,
	             [this, Done, Check = MoveTemp(Check)](UGGenSession::FRunResult&& Result)
	             {
		             if (Result.HasError())
		             {
			             Check(Result.GetError());
		             }
		             else
		             {
			             AddError(TEXT("the job succeeded"));
		             }
		             Done.Execute();
	             });
}
END_DEFINE_SPEC(FGGenSpec)

void FGGenSpec::Define()
{
	BeforeEach(
	    [this]
	    {
		    TestFalse(TEXT("GGEN_TEST_DIR is empty"), TestDir().IsEmpty());
		    Listener.Reset(NewObject<UGGenTestListener>());
	    });

	AfterEach(
	    [this]
	    {
		    if (Session)
		    {
			    Session->Close();
			    Session.Reset();
		    }
		    Listener.Reset();
	    });

	Describe("Open",
	         [this]
	         {
		         LatentIt("fails with BINARY_UNAVAILABLE when the binary is missing and downloads are off", Timeout,
		                  [this](const FDoneDelegate& Done)
		                  {
			                  FGGenOptions Options = FakeOptions();
			                  Options.BinaryDir = FPaths::Combine(TestDir(), TEXT("empty"));
			                  Options.bDownload = false;
			                  UGGenSession::Open(Options,
			                                     [this, Done](UGGenSession::FOpenResult&& Result)
			                                     {
				                                     if (Result.HasError())
				                                     {
					                                     TestEqual(TEXT("Code"), Result.GetError().Code,
					                                               TEXT("BINARY_UNAVAILABLE"));
				                                     }
				                                     else
				                                     {
					                                     Session.Reset(Result.GetValue());
					                                     AddError(TEXT("the session opened"));
				                                     }
				                                     Done.Execute();
			                                     });
		                  });

		         LatentIt("Open GGen Session fires OnOpened with an open session", Timeout,
		                  [this](const FDoneDelegate& Done)
		                  {
			                  Listener->Opened = [this, Done](UGGenSession* Opened)
			                  {
				                  Session.Reset(Opened);
				                  TestTrue(TEXT("IsOpen"), Opened->IsOpen());
				                  TestEqual(TEXT("GetBackend"), Opened->GetBackend(), TEXT("cpu"));
				                  Done.Execute();
			                  };
			                  Listener->Failed = [this, Done](const FGGenError& Error)
			                  {
				                  AddError(ErrorText(Error));
				                  Done.Execute();
			                  };
			                  UGGenOpenSessionAction* Action = UGGenOpenSessionAction::OpenGGenSession(FakeOptions());
			                  Action->OnOpened.AddDynamic(Listener.Get(), &UGGenTestListener::OnOpened);
			                  Action->OnFailed.AddDynamic(Listener.Get(), &UGGenTestListener::OnFailed);
			                  Action->Activate();
		                  });
	         });

	Describe(
	    "A session",
	    [this]
	    {
		    LatentBeforeEach(Timeout,
		                     [this](const FDoneDelegate& Done)
		                     {
			                     UGGenSession::Open(FakeOptions(),
			                                        [this, Done](UGGenSession::FOpenResult&& Result)
			                                        {
				                                        if (Result.HasError())
				                                        {
					                                        AddError(ErrorText(Result.GetError()));
				                                        }
				                                        else
				                                        {
					                                        Session.Reset(Result.GetValue());
				                                        }
				                                        Done.Execute();
			                                        });
		                     });

		    LatentIt("converts an image output to a texture of its size",
		             [this](const FDoneDelegate& Done)
		             {
			             ExpectResult(FGGenRequest(ImageKind, ImageInputs), Done,
			                          [this](const FGGenResult& Result)
			                          {
				                          const FGGenOutput* Image = Result.FindByType(TEXT("image"));
				                          if (!TestNotNull(TEXT("image output"), Image))
				                          {
					                          return;
				                          }
				                          FGGenError Error;
				                          UTexture2D* Texture = UGGenOutputs::ToTexture2D(*Image, Error);
				                          if (!TestNotNull(TEXT("texture"), Texture))
				                          {
					                          AddError(ErrorText(Error));
					                          return;
				                          }
				                          TestEqual(TEXT("SizeX"), Texture->GetSizeX(), 256);
				                          TestEqual(TEXT("SizeY"), Texture->GetSizeY(), 320);
			                          });
		             });

		    LatentIt("converts an images output to a texture per frame",
		             [this](const FDoneDelegate& Done)
		             {
			             FGGenRequest Request(VideoKind, VideoInputs, VideoParams);
			             Request.Formats = TEXT(R"({"images": "png"})");
			             ExpectResult(Request, Done,
			                          [this](const FGGenResult& Result)
			                          {
				                          const FGGenOutput* Images = Result.FindByType(TEXT("images"));
				                          if (!TestNotNull(TEXT("images output"), Images))
				                          {
					                          return;
				                          }
				                          FGGenError Error;
				                          TArray<UTexture2D*> Textures = UGGenOutputs::ToTexture2DArray(*Images, Error);
				                          TestEqual(TEXT("textures"), Textures.Num(), 9);
				                          for (UTexture2D* Texture : Textures)
				                          {
					                          TestEqual(TEXT("SizeX"), Texture->GetSizeX(), 64);
					                          TestEqual(TEXT("SizeY"), Texture->GetSizeY(), 32);
				                          }
			                          });
		             });

		    LatentIt("converts an audio output to a sound wave of its length",
		             [this](const FDoneDelegate& Done)
		             {
			             ExpectResult(FGGenRequest(AudioKind, AudioInputs, AudioParams), Done,
			                          [this](const FGGenResult& Result)
			                          {
				                          const FGGenOutput* Audio = Result.FindByType(TEXT("audio"));
				                          if (!TestNotNull(TEXT("audio output"), Audio))
				                          {
					                          return;
				                          }
				                          FGGenError Error;
				                          USoundWave* Sound = UGGenOutputs::ToSoundWave(*Audio, Error);
				                          if (!TestNotNull(TEXT("sound wave"), Sound))
				                          {
					                          AddError(ErrorText(Error));
					                          return;
				                          }
				                          TestEqual(TEXT("NumChannels"), Sound->NumChannels, Audio->Channels);
				                          TestEqual(TEXT("Duration"), Sound->Duration, 0.5f, 0.01f);
			                          });
		             });

		    LatentIt("converts a video output to a media source of its file",
		             [this](const FDoneDelegate& Done)
		             {
			             ExpectResult(FGGenRequest(VideoKind, VideoInputs, VideoParams), Done,
			                          [this](const FGGenResult& Result)
			                          {
				                          const FGGenOutput* Video = Result.FindByType(TEXT("video"));
				                          if (!TestNotNull(TEXT("video output"), Video))
				                          {
					                          return;
				                          }
				                          FGGenError Error;
				                          UFileMediaSource* Source = UGGenOutputs::ToMediaSource(*Video, Error);
				                          if (!TestNotNull(TEXT("media source"), Source))
				                          {
					                          AddError(ErrorText(Error));
					                          return;
				                          }
				                          TestTrue(TEXT("GetFullPath"),
				                                   FPaths::IsSamePath(Source->GetFullPath(), Video->Path));
				                          TestTrue(TEXT("Validate"), Source->Validate());
			                          });
		             });

		    LatentIt(
		        "reads a transcript output's text, language and spans",
		        [this](const FDoneDelegate& Done)
		        {
			        Session->Run(
			            FGGenRequest(AudioKind, AudioInputs, AudioParams),
			            [this, Done](UGGenSession::FRunResult&& Audio)
			            {
				            if (Audio.HasError())
				            {
					            AddError(ErrorText(Audio.GetError()));
					            Done.Execute();
					            return;
				            }
				            const FString Path =
				                Audio.GetValue().Outputs.FindChecked(TEXT("audio")).Path.Replace(TEXT("\\"), TEXT("/"));
				            const FString Inputs = FString::Printf(TEXT(R"({"audios": ["%s"]})"), *Path);
				            ExpectResult(FGGenRequest(TranscriptKind, Inputs, TEXT(R"({"language": "ja"})")), Done,
				                         [this](const FGGenResult& Result)
				                         {
					                         FGGenError Error;
					                         const FGGenTranscript Transcript = UGGenOutputs::ToTranscript(
					                             Result.Outputs.FindChecked(TEXT("transcript")), Error);
					                         TestEqual(TEXT("Code"), Error.Code, FString());
					                         TestEqual(TEXT("Text"), Transcript.Text, TEXT("Good morning."));
					                         TestEqual(TEXT("Language"), Transcript.Language, TEXT("ja"));
					                         if (TestEqual(TEXT("Spans"), Transcript.Spans.Num(), 2))
					                         {
						                         TestEqual(TEXT("Spans[1].Text"), Transcript.Spans[1].Text,
						                                   TEXT("morning."));
						                         TestEqual(TEXT("Spans[1].Start"), Transcript.Spans[1].Start, 0.4);
						                         TestEqual(TEXT("Spans[1].End"), Transcript.Spans[1].End, 1.0);
					                         }
				                         });
			            });
		        });

		    LatentIt(
		        "reads a beats output's beats and downbeats",
		        [this](const FDoneDelegate& Done)
		        {
			        Session->Run(
			            FGGenRequest(AudioKind, AudioInputs, AudioParams),
			            [this, Done](UGGenSession::FRunResult&& Audio)
			            {
				            if (Audio.HasError())
				            {
					            AddError(ErrorText(Audio.GetError()));
					            Done.Execute();
					            return;
				            }
				            const FString Path =
				                Audio.GetValue().Outputs.FindChecked(TEXT("audio")).Path.Replace(TEXT("\\"), TEXT("/"));
				            const FString Inputs = FString::Printf(TEXT(R"({"audios": ["%s"]})"), *Path);
				            ExpectResult(FGGenRequest(BeatsKind, Inputs, TEXT("{}")), Done,
				                         [this](const FGGenResult& Result)
				                         {
					                         FGGenError Error;
					                         const FGGenBeats Beats = UGGenOutputs::ToBeats(
					                             Result.Outputs.FindChecked(TEXT("beats")), Error);
					                         TestEqual(TEXT("Code"), Error.Code, FString());
					                         if (TestEqual(TEXT("Beats"), Beats.Beats.Num(), 5))
					                         {
						                         TestEqual(TEXT("Beats[4]"), Beats.Beats[4], 2.5);
					                         }
					                         if (TestEqual(TEXT("Downbeats"), Beats.Downbeats.Num(), 2))
					                         {
						                         TestEqual(TEXT("Downbeats[1]"), Beats.Downbeats[1], 2.5);
					                         }
				                         });
			            });
		        });

		    LatentIt(
		        "reads an estimate's rasters and intrinsics",
		        [this](const FDoneDelegate& Done)
		        {
			        Session->Run(
			            FGGenRequest(ImageKind, ImageInputs),
			            [this, Done](UGGenSession::FRunResult&& Image)
			            {
				            if (Image.HasError())
				            {
					            AddError(ErrorText(Image.GetError()));
					            Done.Execute();
					            return;
				            }
				            const FString Path =
				                Image.GetValue().Outputs.FindChecked(TEXT("image")).Path.Replace(TEXT("\\"), TEXT("/"));
				            const FString Inputs = FString::Printf(TEXT(R"({"images": ["%s"]})"), *Path);
				            ExpectResult(FGGenRequest(EstimateKind, Inputs, TEXT("{}")), Done,
				                         [this](const FGGenResult& Result)
				                         {
					                         const FGGenOutput& Normal = Result.Outputs.FindChecked(TEXT("normal"));
					                         TestEqual(TEXT("Normal.Type"), Normal.Type, TEXT("raster"));
					                         TestEqual(TEXT("Normal.Width"), Normal.Width, 256);
					                         TestEqual(TEXT("Normal.Height"), Normal.Height, 320);
					                         TestEqual(TEXT("Normal.Channels"), Normal.Channels, 3);
					                         TestEqual(TEXT("Normal.Dtype"), Normal.Dtype, TEXT("float32"));
					                         TestEqual(TEXT("Normal.ByteOrder"), Normal.ByteOrder, TEXT("little"));
					                         TestEqual(TEXT("Normal.Layout"), Normal.Layout, TEXT("hwc"));
					                         FGGenError Error;
					                         const FGGenIntrinsics Intrinsics = UGGenOutputs::ToIntrinsics(
					                             Result.Outputs.FindChecked(TEXT("intrinsics")), Error);
					                         TestEqual(TEXT("Code"), Error.Code, FString());
					                         if (TestEqual(TEXT("Matrix"), Intrinsics.Matrix.Num(), 9))
					                         {
						                         TestEqual(TEXT("Matrix[2]"), Intrinsics.Matrix[2], 128.0);
						                         TestEqual(TEXT("Matrix[8]"), Intrinsics.Matrix[8], 1.0);
					                         }
				                         });
			            });
		        });

		    LatentIt(
		        "reads an embedding output's vector",
		        [this](const FDoneDelegate& Done)
		        {
			        Session->Run(
			            FGGenRequest(ImageKind, ImageInputs),
			            [this, Done](UGGenSession::FRunResult&& Image)
			            {
				            if (Image.HasError())
				            {
					            AddError(ErrorText(Image.GetError()));
					            Done.Execute();
					            return;
				            }
				            const FString Path =
				                Image.GetValue().Outputs.FindChecked(TEXT("image")).Path.Replace(TEXT("\\"), TEXT("/"));
				            const FString Inputs = FString::Printf(TEXT(R"({"images": ["%s"]})"), *Path);
				            ExpectResult(FGGenRequest(EmbeddingKind, Inputs, TEXT("{}")), Done,
				                         [this](const FGGenResult& Result)
				                         {
					                         FGGenError Error;
					                         const FGGenEmbedding Embedding = UGGenOutputs::ToEmbedding(
					                             Result.Outputs.FindChecked(TEXT("embedding")), Error);
					                         TestEqual(TEXT("Code"), Error.Code, FString());
					                         if (TestEqual(TEXT("Vector"), Embedding.Vector.Num(), 3))
					                         {
						                         TestEqual(TEXT("Vector[2]"), Embedding.Vector[2], 0.8);
					                         }
				                         });
			            });
		        });

		    LatentIt(
		        "reads a detections output's objects",
		        [this](const FDoneDelegate& Done)
		        {
			        Session->Run(
			            FGGenRequest(ImageKind, ImageInputs),
			            [this, Done](UGGenSession::FRunResult&& Image)
			            {
				            if (Image.HasError())
				            {
					            AddError(ErrorText(Image.GetError()));
					            Done.Execute();
					            return;
				            }
				            const FString Path =
				                Image.GetValue().Outputs.FindChecked(TEXT("image")).Path.Replace(TEXT("\\"), TEXT("/"));
				            const FString Inputs = FString::Printf(TEXT(R"({"images": ["%s"]})"), *Path);
				            ExpectResult(FGGenRequest(DetectionsKind, Inputs, TEXT("{}")), Done,
				                         [this](const FGGenResult& Result)
				                         {
					                         FGGenError Error;
					                         const FGGenDetections Detections = UGGenOutputs::ToDetections(
					                             Result.Outputs.FindChecked(TEXT("detections")), Error);
					                         TestEqual(TEXT("Code"), Error.Code, FString());
					                         if (TestEqual(TEXT("Detections"), Detections.Detections.Num(), 2))
					                         {
						                         const FGGenDetection& Detection = Detections.Detections[0];
						                         TestEqual(TEXT("Label"), Detection.Label, TEXT("cup"));
						                         TestEqual(TEXT("Score"), Detection.Score, 0.75);
						                         TestEqual(TEXT("Box.X1"), Detection.Box.X1, 128);
						                         TestEqual(TEXT("Box.Y1"), Detection.Box.Y1, 320);
					                         }
				                         });
			            });
		        });

		    LatentIt(
		        "reads a shots output's shots",
		        [this](const FDoneDelegate& Done)
		        {
			        Session->Run(
			            FGGenRequest(ImageKind, ImageInputs),
			            [this, Done](UGGenSession::FRunResult&& Image)
			            {
				            if (Image.HasError())
				            {
					            AddError(ErrorText(Image.GetError()));
					            Done.Execute();
					            return;
				            }
				            const FString Path =
				                Image.GetValue().Outputs.FindChecked(TEXT("image")).Path.Replace(TEXT("\\"), TEXT("/"));
				            const FString Inputs = FString::Printf(
				                TEXT(R"({"videos": [{"fps": 24, "frames": ["%s", "%s"]}]})"), *Path, *Path);
				            ExpectResult(FGGenRequest(ShotsKind, Inputs, TEXT("{}")), Done,
				                         [this](const FGGenResult& Result)
				                         {
					                         FGGenError Error;
					                         const FGGenShots Shots = UGGenOutputs::ToShots(
					                             Result.Outputs.FindChecked(TEXT("shots")), Error);
					                         TestEqual(TEXT("Code"), Error.Code, FString());
					                         TestEqual(TEXT("Fps"), Shots.Fps, 24.0);
					                         if (TestEqual(TEXT("Shots"), Shots.Shots.Num(), 2))
					                         {
						                         TestEqual(TEXT("Start"), Shots.Shots[1].Start, 1);
						                         TestEqual(TEXT("End"), Shots.Shots[1].End, 2);
					                         }
				                         });
			            });
		        });

		    LatentIt(
		        "reads a tracks output's tracks",
		        [this](const FDoneDelegate& Done)
		        {
			        Session->Run(
			            FGGenRequest(ImageKind, ImageInputs),
			            [this, Done](UGGenSession::FRunResult&& Image)
			            {
				            if (Image.HasError())
				            {
					            AddError(ErrorText(Image.GetError()));
					            Done.Execute();
					            return;
				            }
				            const FString Path =
				                Image.GetValue().Outputs.FindChecked(TEXT("image")).Path.Replace(TEXT("\\"), TEXT("/"));
				            const FString Inputs = FString::Printf(
				                TEXT(R"({"videos": [{"fps": 24, "frames": ["%s", "%s"]}]})"), *Path, *Path);
				            ExpectResult(FGGenRequest(TracksKind, Inputs, TEXT("{}")), Done,
				                         [this](const FGGenResult& Result)
				                         {
					                         FGGenError Error;
					                         const FGGenTracks Tracks = UGGenOutputs::ToTracks(
					                             Result.Outputs.FindChecked(TEXT("tracks")), Error);
					                         TestEqual(TEXT("Code"), Error.Code, FString());
					                         TestEqual(TEXT("Fps"), Tracks.Fps, 24.0);
					                         if (TestEqual(TEXT("Tracks"), Tracks.Tracks.Num(), 2))
					                         {
						                         const FGGenObjectTrack& Track = Tracks.Tracks[0];
						                         TestEqual(TEXT("Id"), Track.Id, 1);
						                         TestEqual(TEXT("Label"), Track.Label, FString(TEXT("cup")));
						                         if (TestEqual(TEXT("Boxes"), Track.Boxes.Num(), 2))
						                         {
							                         TestEqual(TEXT("Frame"), Track.Boxes[1].Frame, 1);
						                         }
					                         }
				                         });
			            });
		        });

		    LatentIt(
		        "reads a poses output's poses",
		        [this](const FDoneDelegate& Done)
		        {
			        Session->Run(
			            FGGenRequest(ImageKind, ImageInputs),
			            [this, Done](UGGenSession::FRunResult&& Image)
			            {
				            if (Image.HasError())
				            {
					            AddError(ErrorText(Image.GetError()));
					            Done.Execute();
					            return;
				            }
				            const FString Path =
				                Image.GetValue().Outputs.FindChecked(TEXT("image")).Path.Replace(TEXT("\\"), TEXT("/"));
				            const FString Inputs = FString::Printf(TEXT(R"({"images": ["%s"]})"), *Path);
				            ExpectResult(
				                FGGenRequest(
				                    PosesKind, Inputs,
				                    TEXT(
				                        R"({"boxes": [{"x0": 0, "y0": 0, "x1": 24, "y1": 32}, {"x0": 24, "y0": 0, "x1": 48, "y1": 32}]})")),
				                Done,
				                [this](const FGGenResult& Result)
				                {
					                FGGenError Error;
					                const FGGenPoses Poses =
					                    UGGenOutputs::ToPoses(Result.Outputs.FindChecked(TEXT("poses")), Error);
					                TestEqual(TEXT("Code"), Error.Code, FString());
					                if (TestEqual(TEXT("Poses"), Poses.Poses.Num(), 2) &&
					                    TestEqual(TEXT("Keypoints"), Poses.Poses[1].Keypoints.Num(), 2))
					                {
						                TestEqual(TEXT("Score"), Poses.Poses[1].Keypoints[0].Score, 0.75);
					                }
				                });
			            });
		        });

		    LatentIt(
		        "reads a faces output's faces",
		        [this](const FDoneDelegate& Done)
		        {
			        Session->Run(
			            FGGenRequest(ImageKind, ImageInputs),
			            [this, Done](UGGenSession::FRunResult&& Image)
			            {
				            if (Image.HasError())
				            {
					            AddError(ErrorText(Image.GetError()));
					            Done.Execute();
					            return;
				            }
				            const FString Path =
				                Image.GetValue().Outputs.FindChecked(TEXT("image")).Path.Replace(TEXT("\\"), TEXT("/"));
				            const FString Inputs = FString::Printf(TEXT(R"({"images": ["%s"]})"), *Path);
				            ExpectResult(FGGenRequest(FacesKind, Inputs, TEXT(R"({"scoreThreshold": 0.7})")), Done,
				                         [this](const FGGenResult& Result)
				                         {
					                         FGGenError Error;
					                         const FGGenFaces Faces = UGGenOutputs::ToFaces(
					                             Result.Outputs.FindChecked(TEXT("faces")), Error);
					                         TestEqual(TEXT("Code"), Error.Code, FString());
					                         if (TestEqual(TEXT("Faces"), Faces.Faces.Num(), 1) &&
					                             TestEqual(TEXT("Landmarks"), Faces.Faces[0].Landmarks.Num(), 5))
					                         {
						                         TestEqual(TEXT("X"), Faces.Faces[0].Landmarks[1].X, 18.0);
					                         }
				                         });
			            });
		        });

		    LatentIt(
		        "reads a caption output's caption",
		        [this](const FDoneDelegate& Done)
		        {
			        Session->Run(
			            FGGenRequest(ImageKind, ImageInputs),
			            [this, Done](UGGenSession::FRunResult&& Image)
			            {
				            if (Image.HasError())
				            {
					            AddError(ErrorText(Image.GetError()));
					            Done.Execute();
					            return;
				            }
				            const FString Path =
				                Image.GetValue().Outputs.FindChecked(TEXT("image")).Path.Replace(TEXT("\\"), TEXT("/"));
				            const FString Inputs = FString::Printf(TEXT(R"({"images": ["%s"]})"), *Path);
				            ExpectResult(FGGenRequest(CaptionKind, Inputs, TEXT("{}")), Done,
				                         [this](const FGGenResult& Result)
				                         {
					                         FGGenError Error;
					                         const FGGenCaption Caption = UGGenOutputs::ToCaption(
					                             Result.Outputs.FindChecked(TEXT("caption")), Error);
					                         TestEqual(TEXT("Code"), Error.Code, FString());
					                         TestEqual(TEXT("Text"), Caption.Text, TEXT("a cup and a spoon"));
				                         });
			            });
		        });

		    LatentIt(
		        "reads a classes output's classes",
		        [this](const FDoneDelegate& Done)
		        {
			        Session->Run(
			            FGGenRequest(ImageKind, ImageInputs),
			            [this, Done](UGGenSession::FRunResult&& Image)
			            {
				            if (Image.HasError())
				            {
					            AddError(ErrorText(Image.GetError()));
					            Done.Execute();
					            return;
				            }
				            const FString Path =
				                Image.GetValue().Outputs.FindChecked(TEXT("image")).Path.Replace(TEXT("\\"), TEXT("/"));
				            const FString Inputs = FString::Printf(
				                TEXT(R"({"videos": [{"fps": 24, "frames": ["%s", "%s"]}]})"), *Path, *Path);
				            ExpectResult(FGGenRequest(ClassesKind, Inputs, TEXT("{}")), Done,
				                         [this](const FGGenResult& Result)
				                         {
					                         FGGenError Error;
					                         const FGGenClasses Classes = UGGenOutputs::ToClasses(
					                             Result.Outputs.FindChecked(TEXT("classes")), Error);
					                         TestEqual(TEXT("Code"), Error.Code, FString());
					                         if (TestEqual(TEXT("Classes"), Classes.Classes.Num(), 2))
					                         {
						                         TestEqual(TEXT("Label"), Classes.Classes[0].Label, TEXT("stirring"));
					                         }
				                         });
			            });
		        });

		    LatentIt(
		        "reads a trajectories output's trajectories",
		        [this](const FDoneDelegate& Done)
		        {
			        Session->Run(
			            FGGenRequest(ImageKind, ImageInputs),
			            [this, Done](UGGenSession::FRunResult&& Image)
			            {
				            if (Image.HasError())
				            {
					            AddError(ErrorText(Image.GetError()));
					            Done.Execute();
					            return;
				            }
				            const FString Path =
				                Image.GetValue().Outputs.FindChecked(TEXT("image")).Path.Replace(TEXT("\\"), TEXT("/"));
				            const FString Inputs = FString::Printf(
				                TEXT(
				                    R"({"videos": [{"fps": 24, "frames": ["%s", "%s"]}], "points": [{"x": 4, "y": 8}, {"x": 40, "y": 30}]})"),
				                *Path, *Path);
				            ExpectResult(
				                FGGenRequest(TrajectoriesKind, Inputs, TEXT("{}")), Done,
				                [this](const FGGenResult& Result)
				                {
					                FGGenError Error;
					                const FGGenTrajectories Trajectories = UGGenOutputs::ToTrajectories(
					                    Result.Outputs.FindChecked(TEXT("trajectories")), Error);
					                TestEqual(TEXT("Code"), Error.Code, FString());
					                if (TestEqual(TEXT("Trajectories"), Trajectories.Trajectories.Num(), 2) &&
					                    TestEqual(TEXT("Positions"), Trajectories.Trajectories[1].Positions.Num(), 2))
					                {
						                TestEqual(TEXT("X"), Trajectories.Trajectories[1].Positions[1].X, 41.0);
						                TestFalse(TEXT("Visible"), Trajectories.Trajectories[1].Positions[1].bVisible);
					                }
				                });
			            });
		        });

		    LatentIt(
		        "reads a cameras output's cameras",
		        [this](const FDoneDelegate& Done)
		        {
			        Session->Run(
			            FGGenRequest(ImageKind, ImageInputs),
			            [this, Done](UGGenSession::FRunResult&& Image)
			            {
				            if (Image.HasError())
				            {
					            AddError(ErrorText(Image.GetError()));
					            Done.Execute();
					            return;
				            }
				            const FString Path =
				                Image.GetValue().Outputs.FindChecked(TEXT("image")).Path.Replace(TEXT("\\"), TEXT("/"));
				            const FString Inputs = FString::Printf(
				                TEXT(R"({"videos": [{"fps": 24, "frames": ["%s", "%s"]}]})"), *Path, *Path);
				            ExpectResult(FGGenRequest(CamerasKind, Inputs, TEXT("{}")), Done,
				                         [this](const FGGenResult& Result)
				                         {
					                         FGGenError Error;
					                         const FGGenCameras Cameras = UGGenOutputs::ToCameras(
					                             Result.Outputs.FindChecked(TEXT("cameras")), Error);
					                         TestEqual(TEXT("Code"), Error.Code, FString());
					                         if (TestEqual(TEXT("Cameras"), Cameras.Cameras.Num(), 2) &&
					                             TestEqual(TEXT("Extrinsics"), Cameras.Cameras[1].Extrinsics.Num(), 12))
					                         {
						                         TestEqual(TEXT("X"), Cameras.Cameras[1].Extrinsics[3], 1.0);
					                         }
				                         });
			            });
		        });

		    LatentIt("refuses to convert an output to another type",
		             [this](const FDoneDelegate& Done)
		             {
			             ExpectResult(
			                 FGGenRequest(AudioKind, AudioInputs, AudioParams), Done,
			                 [this](const FGGenResult& Result)
			                 {
				                 FGGenError Error;
				                 TestNull(TEXT("texture"),
				                          UGGenOutputs::ToTexture2D(Result.Outputs.FindChecked(TEXT("audio")), Error));
				                 TestEqual(TEXT("Code"), Error.Code, TEXT("INPUT_INVALID"));
			                 });
		             });

		    LatentIt("reports an invalid request with its field",
		             [this](const FDoneDelegate& Done)
		             {
			             ExpectError(FGGenRequest(VideoKind, VideoInputs, TEXT(R"({"length": 4})")), Done,
			                         [this](const FGGenError& Error)
			                         {
				                         TestEqual(TEXT("Code"), Error.Code, TEXT("INPUT_INVALID"));
				                         TestEqual(TEXT("Field"), Error.Field, TEXT("params.length"));
			                         });
		             });

		    LatentIt("reports a failed job with its message and logs it as an error",
		             [this](const FDoneDelegate& Done)
		             {
			             AddExpectedError(TEXT("boom"), EAutomationExpectedErrorFlags::Contains, 1);
			             ExpectError(
			                 FGGenRequest(ImageKind, TEXT(R"({"prompt": "fail: boom", "width": 256, "height": 256})")),
			                 Done,
			                 [this](const FGGenError& Error)
			                 {
				                 TestEqual(TEXT("Code"), Error.Code, TEXT("INTERNAL"));
				                 TestTrue(TEXT("Message has boom"), Error.Message.Contains(TEXT("boom")));
			                 });
		             });

		    LatentIt("cancels a job",
		             [this](const FDoneDelegate& Done)
		             {
			             FGGenCancellation Cancellation =
			                 Session->Run(FGGenRequest(ImageKind, ImageInputs, TEXT(R"({"steps": 1000})")),
			                              [this, Done](UGGenSession::FRunResult&& Result)
			                              {
				                              TestTrue(TEXT("failed"), Result.HasError());
				                              if (Result.HasError())
				                              {
					                              TestEqual(TEXT("Code"), Result.GetError().Code, TEXT("CANCELLED"));
				                              }
				                              Done.Execute();
			                              });
			             Cancellation.Cancel();
		             });

		    LatentIt("keeps a saved output and removes an unsaved one at close",
		             [this](const FDoneDelegate& Done)
		             {
			             ExpectResult(
			                 FGGenRequest(ImageKind, ImageInputs), Done,
			                 [this](const FGGenResult& Result)
			                 {
				                 FGGenOutput Saved = Result.Outputs.FindChecked(TEXT("image"));
				                 const FString Unsaved = Saved.Path;
				                 const FString Path =
				                     FPaths::Combine(TestDir(), TEXT("out"), TEXT("nested"), TEXT("saved.png"));
				                 IFileManager::Get().Delete(*Path);
				                 FGGenError Error;
				                 if (!TestTrue(TEXT("Save"), UGGenOutputs::Save(Saved, Path, Error)))
				                 {
					                 AddError(ErrorText(Error));
					                 return;
				                 }
				                 TestTrue(TEXT("Path"), FPaths::IsSamePath(Saved.Path, Path));
				                 TestFalse(TEXT("the job's file stays"), IFileManager::Get().FileExists(*Unsaved));
				                 FGGenError TextureError;
				                 TestNotNull(TEXT("texture of the saved file"),
				                             UGGenOutputs::ToTexture2D(Result.Outputs.FindChecked(TEXT("image")),
				                                                       TextureError));
				                 Session->Close();
				                 TestFalse(TEXT("IsOpen"), Session->IsOpen());
				                 TestTrue(TEXT("the saved file stays"), IFileManager::Get().FileExists(*Path));
			                 });
		             });

		    LatentIt("removes unsaved outputs at close",
		             [this](const FDoneDelegate& Done)
		             {
			             ExpectResult(FGGenRequest(ImageKind, ImageInputs), Done,
			                          [this](const FGGenResult& Result)
			                          {
				                          const FString Path = Result.Outputs.FindChecked(TEXT("image")).Path;
				                          TestTrue(TEXT("the file exists"), IFileManager::Get().FileExists(*Path));
				                          Session->Close();
				                          TestFalse(TEXT("the file stays"), IFileManager::Get().FileExists(*Path));
			                          });
		             });

		    LatentIt("cancels a running job when the session is garbage collected",
		             [this](const FDoneDelegate& Done)
		             {
			             Session->Run(FGGenRequest(ImageKind, ImageInputs, TEXT(R"({"steps": 1000})")),
			                          [this, Done](UGGenSession::FRunResult&& Result)
			                          {
				                          TestTrue(TEXT("failed"), Result.HasError());
				                          if (Result.HasError())
				                          {
					                          TestEqual(TEXT("Code"), Result.GetError().Code, TEXT("CANCELLED"));
				                          }
				                          Done.Execute();
			                          });
			             TWeakObjectPtr<UGGenSession> Collected = Session.Get();
			             Session.Reset();
			             CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS);
			             TestFalse(TEXT("the session is collected"), Collected.IsValid());
		             });

		    LatentIt("GGen Run Image fires OnProgress and OnSucceeded with a texture",
		             [this](const FDoneDelegate& Done)
		             {
			             Listener->Image = [this, Done](UTexture2D* Texture, const FGGenOutput& Output)
			             {
				             TestNotNull(TEXT("texture"), Texture);
				             TestEqual(TEXT("Width"), Output.Width, 256);
				             TestTrue(TEXT("progress"), Listener->ProgressCount > 0);
				             TestTrue(TEXT("game thread"), IsInGameThread());
				             Done.Execute();
			             };
			             Listener->Failed = [this, Done](const FGGenError& Error)
			             {
				             AddError(ErrorText(Error));
				             Done.Execute();
			             };
			             UGGenRunImageAction* Action =
			                 UGGenRunImageAction::RunImage(Session.Get(), ImageKind, ImageInputs, FString(), FString());
			             Action->OnSucceeded.AddDynamic(Listener.Get(), &UGGenTestListener::OnImage);
			             Action->OnProgress.AddDynamic(Listener.Get(), &UGGenTestListener::OnProgress);
			             Action->OnFailed.AddDynamic(Listener.Get(), &UGGenTestListener::OnFailed);
			             Action->Activate();
		             });

		    LatentIt("GGen Run Image fires OnFailed without a session",
		             [this](const FDoneDelegate& Done)
		             {
			             Listener->Image = [this, Done](UTexture2D*, const FGGenOutput&)
			             {
				             AddError(TEXT("OnSucceeded fired"));
				             Done.Execute();
			             };
			             Listener->Failed = [this, Done](const FGGenError& Error)
			             {
				             TestEqual(TEXT("Code"), Error.Code, TEXT("PROCESS_EXITED"));
				             Done.Execute();
			             };
			             UGGenRunImageAction* Action =
			                 UGGenRunImageAction::RunImage(nullptr, ImageKind, ImageInputs, FString(), FString());
			             Action->OnSucceeded.AddDynamic(Listener.Get(), &UGGenTestListener::OnImage);
			             Action->OnFailed.AddDynamic(Listener.Get(), &UGGenTestListener::OnFailed);
			             Action->Activate();
		             });
	    });
}
