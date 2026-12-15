#pragma once

#include "CoreMinimal.h"
#include "GGenTypes.h"
#include "Templates/ValueOrError.h"
#include "UObject/Object.h"
#include "GGenSession.generated.h"

struct FGGenClient;

/**
 * A ggen session process, which lives until Close or the object's destruction. Its methods run on the game thread
 * and call their callbacks there. In the editor, a session opened in play closes when play ends.
 */
UCLASS(BlueprintType)
class GGEN_API UGGenSession : public UObject
{
	GENERATED_BODY()

public:
	using FOpenResult = TValueOrError<UGGenSession*, FGGenError>;
	using FGenerateResult = TValueOrError<FGGenResult, FGGenError>;
	using FBundleResult = TValueOrError<void, FGGenError>;

	/**
	 * Resolves the binary, downloading it unless Options turns that off, starts ggen session and calls OnDone with the
	 * session. In a packaged game with GGen/bin in the project directory and Options setting neither BinaryDir nor Url,
	 * it runs that binary without downloading; without Url and ModelDirs, it uses GGen/models when that is there.
	 * OnProgress receives the download of the binary.
	 */
	static FGGenCancellation Open(const FGGenOptions& Options, TFunction<void(FOpenResult&&)> OnDone,
	                              TFunction<void(const FGGenDownloadProgress&)> OnProgress = nullptr);

	/** Writes the binaries and weights of Options. */
	static FGGenCancellation Bundle(const FGGenBundleOptions& Options, TFunction<void(FBundleResult&&)> OnDone,
	                                TFunction<void(const FString& Kind, const FGGenProgress&)> OnProgress = nullptr);

	/** Runs a job and calls OnDone with its result. The log of the job goes to LogGGen. */
	FGGenCancellation Generate(const FGGenRequest& Request, TFunction<void(FGenerateResult&&)> OnDone,
	                           TFunction<void(const FGGenProgress&)> OnProgress = nullptr);

	/** Cancels unfinished jobs, removes unsaved outputs and waits for the process to exit. */
	UFUNCTION(BlueprintCallable, Category = "GGen")
	void Close();

	UFUNCTION(BlueprintPure, Category = "GGen")
	bool IsOpen() const;

	/** The backend that runs jobs. */
	UFUNCTION(BlueprintPure, Category = "GGen")
	FString GetBackend() const;

	/** The project's GGen directory, which holds BundledBinaryDir and BundledModelDir. */
	UFUNCTION(BlueprintPure, Category = "GGen")
	static FString BundleDir();

	UFUNCTION(BlueprintPure, Category = "GGen")
	static FString BundledBinaryDir();

	UFUNCTION(BlueprintPure, Category = "GGen")
	static FString BundledModelDir();

	virtual void BeginDestroy() override;

private:
	friend class FGGenModule;

	static void BeginPlay();
	static void EndPlay();
	static void CloseAll();
	static void Shutdown();

	/** Closes the session on a worker, without waiting for the process to exit. */
	void Release();

	TSharedPtr<FGGenClient> Client;
	/** The client Release closes, which Close waits for. */
	TSharedPtr<FGGenClient> Releasing;
	FString Backend;
	bool bPlaying = false;
};
