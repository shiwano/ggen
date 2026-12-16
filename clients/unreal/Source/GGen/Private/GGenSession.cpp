#include "GGenSession.h"

#include "Async/Async.h"
#include "GGenClient.h"
#include "HAL/FileManager.h"
#include "HttpModule.h"
#include "HAL/PlatformProcess.h"
#include "HAL/PlatformTime.h"
#include "Misc/FileHelper.h"
#include "Misc/ScopeLock.h"
#include "Misc/Paths.h"
#include "Modules/ModuleManager.h"
#include "UObject/Package.h"

#if WITH_EDITOR
#include "Editor.h"
#endif

using namespace GGenDetail;

namespace
{
TArray<TWeakObjectPtr<UGGenSession>> Sessions;
TArray<TWeakPtr<FGGenStop>> PlayOpens;
bool bPlayInEditor = false;
/** The opens and bundles that have not ended. */
TArray<TWeakPtr<FGGenStop>> Pending;
FCriticalSection PostLock;
bool bShutDown = false;
std::atomic<int32> Workers = 0;

/** Queues Fn on the game thread unless the module has shut down. */
void PostToGameThread(TUniqueFunction<void()> Fn)
{
	FScopeLock Lock(&PostLock);
	if (!bShutDown)
	{
		AsyncTask(ENamedThreads::GameThread, MoveTemp(Fn));
	}
}

template <typename FnType> void RunWorker(FnType&& Fn)
{
	++Workers;
	Async(EAsyncExecution::Thread,
	      [Fn = Forward<FnType>(Fn)]() mutable
	      {
		      {
			      std::decay_t<FnType> Run = MoveTemp(Fn);
			      Run();
		      }
		      --Workers;
	      });
}

void Forget(TArray<TWeakPtr<FGGenStop>>& Stops, const TSharedPtr<FGGenStop>& Stop)
{
	Stops.RemoveAll(
	    [&Stop](const TWeakPtr<FGGenStop>& Weak)
	    {
		    return !Weak.IsValid() || Weak.Pin() == Stop;
	    });
}

/** Whether Dir/<version> holds the executable of a backend of this platform, as Build.cs stages them. */
bool HasBundledBackend(const FString& Dir)
{
#if PLATFORM_WINDOWS
	const FString Platform = TEXT("windows-x86_64");
#elif PLATFORM_LINUX
	const FString Platform = TEXT("linux-x86_64");
#else
	const FString Platform = TEXT("darwin-arm64");
#endif
	const TCHAR* Executable = PLATFORM_WINDOWS ? TEXT("ggen.exe") : TEXT("ggen");
	const FString Version = FromUtf8(ggen::server_version);
	for (const TCHAR* Backend : {TEXT("cuda"), TEXT("rocm"), TEXT("vulkan"), TEXT("metal"), TEXT("cpu")})
	{
		if (IFileManager::Get().FileExists(
		        *FPaths::Combine(Dir, Version, Platform + TEXT("-") + Backend, TEXT("bin"), Executable)))
		{
			return true;
		}
	}
	return false;
}

template <typename ArgType> using TSharedCallback = TSharedPtr<TFunction<void(const ArgType&)>>;

template <typename ArgType> TSharedCallback<ArgType> Share(TFunction<void(const ArgType&)>&& Callback)
{
	if (!Callback)
	{
		return nullptr;
	}
	return MakeShared<TFunction<void(const ArgType&)>>(MoveTemp(Callback));
}

template <typename ArgType> void Post(const TSharedCallback<ArgType>& Callback, ArgType Arg)
{
	if (Callback)
	{
		PostToGameThread(
		    [Callback, Arg = MoveTemp(Arg)]
		    {
			    (*Callback)(Arg);
		    });
	}
}

void MarkExecutable(const std::filesystem::path& BinaryDir)
{
#if !PLATFORM_WINDOWS
	namespace fs = std::filesystem;
	try
	{
		for (const fs::directory_entry& Entry : fs::directory_iterator(BinaryDir / ggen::server_version))
		{
			if (!Entry.is_directory())
			{
				continue;
			}
			const bool bProbe = Entry.path().filename().string().ends_with("-probe");
			const fs::path Bin = bProbe ? Entry.path() : Entry.path() / "bin";
			if (!fs::is_directory(Bin))
			{
				continue;
			}
			for (const fs::directory_entry& File : fs::directory_iterator(Bin))
			{
				std::error_code Ignored;
				if (File.is_regular_file())
				{
					fs::permissions(File.path(), fs::perms::owner_exec | fs::perms::group_exec | fs::perms::others_exec,
					                fs::perm_options::add, Ignored);
				}
			}
		}
	}
	catch (const fs::filesystem_error& Error)
	{
		UE_LOG(LogGGen, Warning, TEXT("%s"), *FromUtf8(Error.what()));
	}
#endif
}

void CloseClient(FGGenClient& Client)
{
	try
	{
		Client.GGen.close();
	}
	catch (...)
	{
		UE_LOG(LogGGen, Warning, TEXT("%s"), *CurrentError().Message);
	}
}

/** Closes Client on a worker, or here once the module has shut down. */
void CloseInBackground(TSharedPtr<FGGenClient> Client)
{
	{
		FScopeLock Lock(&PostLock);
		if (!bShutDown)
		{
			RunWorker(
			    [Client = MoveTemp(Client)]
			    {
				    CloseClient(*Client);
			    });
			return;
		}
	}
	CloseClient(*Client);
}

ggen::Options Convert(const FGGenOptions& Options)
{
	ggen::Options Converted;
	for (const FString& Dir : Options.ModelDirs)
	{
		Converted.model_dirs.push_back(ToPath(Dir));
	}
	if (!Options.BinaryDir.IsEmpty())
	{
		Converted.binary_dir = ToPath(Options.BinaryDir);
	}
	Converted.prune_binaries = Options.bPruneBinaries;
	Converted.backend = ToUtf8(Options.Backend);
	if (Options.Device >= 0)
	{
		Converted.device = Options.Device;
	}
	Converted.download = Options.bDownload;
	Converted.engine = ToUtf8(Options.Engine);
	Converted.hf_token = Optional(Options.HfToken);
	Converted.civitai_token = Optional(Options.CivitaiToken);
	Converted.url = Optional(Options.Url);
	Converted.api_key = Optional(Options.ApiKey);
	return Converted;
}
} // namespace

FGGenCancellation UGGenSession::Open(const FGGenOptions& InOptions, TFunction<void(FOpenResult&&)> OnDone,
                                     TFunction<void(const FGGenDownloadProgress&)> OnProgress)
{
	check(IsInGameThread());
	TSharedPtr<FGGenStop> Stop = MakeShared<FGGenStop>();
	const bool bOpenedInPlay = bPlayInEditor;
	Pending.Add(Stop);
	if (bOpenedInPlay)
	{
		PlayOpens.Add(Stop);
	}

	FGGenOptions Options = InOptions;
	const FString Bundle = BundledBinaryDir();
	const bool bBundled =
	    !GIsEditor && Options.BinaryDir.IsEmpty() && Options.Url.IsEmpty() && HasBundledBackend(Bundle);
	if (bBundled)
	{
		Options.BinaryDir = Bundle;
		Options.bDownload = false;
	}
	if (!GIsEditor && Options.Url.IsEmpty() && Options.ModelDirs.IsEmpty() &&
	    IFileManager::Get().DirectoryExists(*BundledModelDir()))
	{
		Options.ModelDirs.Add(BundledModelDir());
	}

	ggen::Options Arguments = Convert(Options);
	Arguments.stop_token = Stop->Source.get_token();
	TSharedCallback<FGGenDownloadProgress> Progress = Share(MoveTemp(OnProgress));
	if (Progress)
	{
		Arguments.on_download = [Progress, LastPost = -1.0](const ggen::DownloadProgress& Download) mutable
		{
			const double Now = FPlatformTime::Seconds();
			if (Download.completed != Download.total && Now - LastPost < 0.1)
			{
				return;
			}
			LastPost = Now;
			FGGenDownloadProgress Downloading;
			Downloading.Backend = FromUtf8(Download.backend);
			Downloading.Completed = Download.completed;
			Downloading.Total = Download.total;
			Post(Progress, MoveTemp(Downloading));
		};
	}

	RunWorker(
	    [Arguments = MoveTemp(Arguments), bBundled, Stop, bOpenedInPlay, OnDone = MoveTemp(OnDone)]() mutable
	    {
		    TSharedPtr<FGGenClient> Client;
		    TOptional<FGGenError> Error;
		    try
		    {
			    if (bBundled)
			    {
				    MarkExecutable(Arguments.binary_dir);
			    }
			    Client = MakeShared<FGGenClient>(ggen::GGen::open(std::move(Arguments)));
		    }
		    catch (...)
		    {
			    Error = CurrentError();
		    }
		    PostToGameThread(
		        [Client = MoveTemp(Client), Error = MoveTemp(Error), Stop, bOpenedInPlay,
		         OnDone = MoveTemp(OnDone)]() mutable
		        {
			        Forget(PlayOpens, Stop);
			        Forget(Pending, Stop);
			        if (Error)
			        {
				        OnDone(MakeError(MoveTemp(*Error)));
				        return;
			        }
			        if (Stop->Source.stop_requested())
			        {
				        CloseInBackground(MoveTemp(Client));
				        OnDone(MakeError(NewError(TEXT("CANCELLED"), TEXT("the open was cancelled"))));
				        return;
			        }
			        UGGenSession* Session = NewObject<UGGenSession>(GetTransientPackage());
			        Session->Client = MoveTemp(Client);
			        Session->Backend = FromUtf8(Session->Client->GGen.backend());
			        Session->bPlaying = bOpenedInPlay;
			        Sessions.RemoveAll(
			            [](const TWeakObjectPtr<UGGenSession>& Open)
			            {
				            return !Open.IsValid();
			            });
			        Sessions.Add(Session);
			        OnDone(MakeValue(Session));
		        });
	    });
	return FGGenCancellation(Stop);
}

FGGenCancellation UGGenSession::Bundle(const FGGenBundleOptions& Options, TFunction<void(FBundleResult&&)> OnDone,
                                       TFunction<void(const FString& Kind, const FGGenProgress&)> OnProgress)
{
	check(IsInGameThread());
	TSharedPtr<FGGenStop> Stop = MakeShared<FGGenStop>();
	Pending.Add(Stop);
	ggen::BundleOptions Arguments;
	for (const FString& Kind : Options.Models)
	{
		Arguments.models.emplace_back(ToUtf8(Kind));
	}
	Arguments.platform = ToUtf8(Options.Platform);
	for (const FString& Backend : Options.Backends)
	{
		Arguments.backends.push_back(ToUtf8(Backend));
	}
	if (!Options.BinaryDir.IsEmpty())
	{
		Arguments.binary_dir = ToPath(Options.BinaryDir);
	}
	else if (!Options.Backends.IsEmpty())
	{
		Arguments.binary_dir = ToPath(BundledBinaryDir());
	}
	Arguments.model_dirs.push_back(ToPath(Options.ModelDir.IsEmpty() ? BundledModelDir() : Options.ModelDir));
	Arguments.hf_token = Optional(Options.HfToken);
	Arguments.civitai_token = Optional(Options.CivitaiToken);
	Arguments.verify = Options.bVerify;
	Arguments.stop_token = Stop->Source.get_token();
	if (OnProgress)
	{
		auto Progress = MakeShared<TFunction<void(const FString&, const FGGenProgress&)>>(MoveTemp(OnProgress));
		Arguments.on_progress = [Progress](const std::string& Kind, const ggen::Progress& Source)
		{
			PostToGameThread(
			    [Progress, Name = FromUtf8(Kind), Converted = ConvertProgress(Source)]
			    {
				    (*Progress)(Name, Converted);
			    });
		};
	}

	RunWorker(
	    [Arguments = MoveTemp(Arguments), Stop, OnDone = MoveTemp(OnDone)]() mutable
	    {
		    TOptional<FGGenError> Error;
		    try
		    {
			    ggen::GGen::bundle(std::move(Arguments));
		    }
		    catch (...)
		    {
			    Error = CurrentError();
		    }
		    // Build.cs lists the bundle's files for staging; a newer stamp makes the build list them again.
		    FFileHelper::SaveStringToFile(
		        FString(), *FPaths::Combine(FPaths::ProjectIntermediateDir(), TEXT("GGen"), TEXT("Bundle.stamp")));
		    PostToGameThread(
		        [Error = MoveTemp(Error), Stop, OnDone = MoveTemp(OnDone)]() mutable
		        {
			        Forget(Pending, Stop);
			        if (Error)
			        {
				        OnDone(MakeError(MoveTemp(*Error)));
			        }
			        else
			        {
				        OnDone(MakeValue());
			        }
		        });
	    });
	return FGGenCancellation(Stop);
}

FGGenCancellation UGGenSession::Generate(const FGGenRequest& Request, TFunction<void(FGenerateResult&&)> OnDone,
                                         TFunction<void(const FGGenProgress&)> OnProgress)
{
	check(IsInGameThread());
	TSharedPtr<FGGenStop> Stop = MakeShared<FGGenStop>();
	TSharedCallback<FGGenProgress> Progress = Share(MoveTemp(OnProgress));
	TOptional<ggen::Job> Job;
	try
	{
		if (!Client)
		{
			throw ggen::GGenError("PROCESS_EXITED", "the session is closed");
		}
		ggen::GenerateOptions Options;
		Options.inputs = ParseObject(Request.Inputs, "inputs");
		if (Options.inputs.is_null())
		{
			Options.inputs = ggen::json::object();
		}
		Options.params = ParseObject(Request.Params, "params");
		if (Options.params.is_null())
		{
			Options.params = ggen::json::object();
		}
		Options.formats = ParseObject(Request.Formats, "formats");
		Options.components = ParseObject(Request.Components, "components");
		Options.id = ToUtf8(Request.Id);
		if (Progress)
		{
			Options.on_progress = [Progress](const ggen::Progress& Source)
			{
				Post(Progress, ConvertProgress(Source));
			};
		}
		Options.on_log = &LogRecord;
		Options.stop_token = Stop->Source.get_token();
		Job.Emplace(Client->GGen.submit(ToUtf8(Request.Kind), std::move(Options)));
	}
	catch (...)
	{
		AsyncTask(ENamedThreads::GameThread,
		          [Error = CurrentError(), OnDone = MoveTemp(OnDone)]() mutable
		          {
			          OnDone(MakeError(MoveTemp(Error)));
		          });
		return FGGenCancellation(Stop);
	}

	RunWorker(
	    [Job = MoveTemp(*Job), OnDone = MoveTemp(OnDone)]() mutable
	    {
		    TOptional<FGGenResult> Result;
		    TOptional<FGGenError> Error;
		    try
		    {
			    Result = ConvertResult(Job.result());
		    }
		    catch (...)
		    {
			    Error = CurrentError();
		    }
		    PostToGameThread(
		        [Result = MoveTemp(Result), Error = MoveTemp(Error), OnDone = MoveTemp(OnDone)]() mutable
		        {
			        if (Error)
			        {
				        OnDone(MakeError(MoveTemp(*Error)));
			        }
			        else
			        {
				        OnDone(MakeValue(MoveTemp(*Result)));
			        }
		        });
	    });
	return FGGenCancellation(Stop);
}

void UGGenSession::Close()
{
	TSharedPtr<FGGenClient> Closing = MoveTemp(Client);
	Client.Reset();
	if (Closing)
	{
		CloseClient(*Closing);
	}
	if (TSharedPtr<FGGenClient> Released = MoveTemp(Releasing))
	{
		Releasing.Reset();
		CloseClient(*Released);
	}
}

void UGGenSession::Release()
{
	if (Client)
	{
		Releasing = MoveTemp(Client);
		Client.Reset();
		CloseInBackground(Releasing);
	}
}

bool UGGenSession::IsOpen() const
{
	return Client && !Client->GGen.closed() && !Client->GGen.exited();
}

FString UGGenSession::GetBackend() const
{
	return Backend;
}

FString UGGenSession::BundleDir()
{
	return FPaths::ConvertRelativePathToFull(FPaths::Combine(FPaths::ProjectDir(), TEXT("GGen")));
}

FString UGGenSession::BundledBinaryDir()
{
	return FPaths::Combine(BundleDir(), TEXT("bin"));
}

FString UGGenSession::BundledModelDir()
{
	return FPaths::Combine(BundleDir(), TEXT("models"));
}

void UGGenSession::BeginDestroy()
{
	Release();
	Super::BeginDestroy();
}

void UGGenSession::BeginPlay()
{
	bPlayInEditor = true;
}

void UGGenSession::EndPlay()
{
	bPlayInEditor = false;
	for (const TWeakPtr<FGGenStop>& Open : PlayOpens)
	{
		if (TSharedPtr<FGGenStop> Stop = Open.Pin())
		{
			Stop->Source.request_stop();
		}
	}
	PlayOpens.Empty();
	for (const TWeakObjectPtr<UGGenSession>& Open : Sessions)
	{
		if (UGGenSession* Session = Open.Get(); Session && Session->bPlaying)
		{
			Session->Release();
		}
	}
	Sessions.RemoveAll(
	    [](const TWeakObjectPtr<UGGenSession>& Open)
	    {
		    return !Open.IsValid() || !Open->Client;
	    });
}

void UGGenSession::Shutdown()
{
	{
		FScopeLock Lock(&PostLock);
		bShutDown = true;
	}
	for (const TWeakPtr<FGGenStop>& Open : Pending)
	{
		if (TSharedPtr<FGGenStop> Stop = Open.Pin())
		{
			Stop->Source.request_stop();
		}
	}
	Pending.Empty();
	CloseAll();
	const double Deadline = FPlatformTime::Seconds() + 10.0;
	while (Workers > 0 && FPlatformTime::Seconds() < Deadline)
	{
		FPlatformProcess::Sleep(0.01f);
	}
	if (Workers > 0)
	{
		UE_LOG(LogGGen, Warning, TEXT("%d ggen workers still run at shutdown"), Workers.load());
	}
}

void UGGenSession::CloseAll()
{
	EndPlay();
	for (const TWeakObjectPtr<UGGenSession>& Open : Sessions)
	{
		if (UGGenSession* Session = Open.Get())
		{
			Session->Close();
		}
	}
	Sessions.Empty();
}

class FGGenModule : public IModuleInterface
{
public:
	virtual void StartupModule() override
	{
		FModuleManager::LoadModuleChecked<FHttpModule>(TEXT("HTTP"));
#if WITH_EDITOR
		BeginPIE = FEditorDelegates::PreBeginPIE.AddLambda(
		    [](bool)
		    {
			    UGGenSession::BeginPlay();
		    });
		EndPIE = FEditorDelegates::EndPIE.AddLambda(
		    [](bool)
		    {
			    UGGenSession::EndPlay();
		    });
#endif
	}

	virtual bool SupportsDynamicReloading() override { return false; }

	virtual void ShutdownModule() override
	{
#if WITH_EDITOR
		FEditorDelegates::PreBeginPIE.Remove(BeginPIE);
		FEditorDelegates::EndPIE.Remove(EndPIE);
#endif
		UGGenSession::Shutdown();
	}

private:
	FDelegateHandle BeginPIE;
	FDelegateHandle EndPIE;
};

IMPLEMENT_MODULE(FGGenModule, GGen)
