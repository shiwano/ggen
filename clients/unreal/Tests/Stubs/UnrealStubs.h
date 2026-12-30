// The parts of the Unreal Engine API the plugin and its tests use, enough to compile them without the engine.
#pragma once

#include <cstdint>
#include <functional>
#include <algorithm>
#include <atomic>
#include <cstring>
#include <map>
#include <mutex>
#include <thread>
#include <memory>
#include <optional>
#include <string>
#include <tuple>
#include <utility>
#include <variant>
#include <vector>

#include "HAL/Platform.h"

#define GGEN_API
#define UCLASS(...)
#define USTRUCT(...)
#define UPROPERTY(...)
#define UFUNCTION(...)
#define UPARAM(...)
#define GENERATED_BODY()
#define check(x) ((void)(x))
#define PURE_VIRTUAL(Function, ...) {__VA_ARGS__}

#define DECLARE_LOG_CATEGORY_EXTERN(Name, Verbosity, Compile)                                                          \
	struct F##Name                                                                                                     \
	{                                                                                                                  \
	};                                                                                                                 \
	extern F##Name Name;
#define DEFINE_LOG_CATEGORY(Name) F##Name Name;
#define UE_LOG(Category, Verbosity, Format, ...) ((void)(Category), (void)(Format))
#define IMPLEMENT_MODULE(Class, Name) static Class Name##Module;
#define DECLARE_DYNAMIC_MULTICAST_DELEGATE(Name)                                                                       \
	struct Name                                                                                                        \
	{                                                                                                                  \
		template <typename U> void AddDynamic(U*, void (U::*)()) {}                                                    \
		void Broadcast() const {}                                                                                      \
	};
#define DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(Name, T1, N1)                                                      \
	struct Name                                                                                                        \
	{                                                                                                                  \
		template <typename U> void AddDynamic(U*, void (U::*)(T1)) {}                                                  \
		void Broadcast(T1) const {}                                                                                    \
	};
#define DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(Name, T1, N1, T2, N2)                                             \
	struct Name                                                                                                        \
	{                                                                                                                  \
		template <typename U> void AddDynamic(U*, void (U::*)(T1, T2)) {}                                              \
		void Broadcast(T1, T2) const {}                                                                                \
	};

template <typename T> std::remove_reference_t<T>&& MoveTemp(T&& Value)
{
	return static_cast<std::remove_reference_t<T>&&>(Value);
}
template <typename T> T&& Forward(std::remove_reference_t<T>& Value)
{
	return static_cast<T&&>(Value);
}

class FString
{
public:
	FString() = default;
	FString(const TCHAR* Text) : Value(Text) {}
	FString(const ANSICHAR* Text) : Value(Text, Text + std::strlen(Text)) {}
	FString(int32 Count, const TCHAR* Text) : Value(Text, static_cast<std::size_t>(Count)) {}
	const TCHAR* operator*() const { return Value.c_str(); }
	bool IsEmpty() const { return Value.empty(); }
	FString TrimStartAndEnd() const { return *this; }
	FString Replace(const TCHAR*, const TCHAR*) const { return *this; }
	bool Contains(const TCHAR*) const { return false; }
	template <typename... T> static FString Printf(const TCHAR* Format, T...) { return Format; }
	bool operator==(const FString& Other) const { return Value == Other.Value; }
	bool operator<(const FString& Other) const { return Value < Other.Value; }
	friend FString operator+(const FString& A, const FString& B)
	{
		FString Result;
		Result.Value = A.Value + B.Value;
		return Result;
	}
	friend FString operator+(const FString& A, const TCHAR* B) { return A + FString(B); }
	friend FString operator+(const TCHAR* A, const FString& B) { return FString(A) + B; }

private:
	std::u16string Value;
};

template <typename T> class TArray
{
public:
	TArray() = default;
	TArray(std::initializer_list<T> Items) : Items(Items) {}
	int32 Num() const { return static_cast<int32>(Items.size()); }
	bool IsEmpty() const { return Items.empty(); }
	void Add(T Item) { Items.push_back(std::move(Item)); }
	void Empty() { Items.clear(); }
	T* GetData() { return Items.data(); }
	const T* GetData() const { return Items.data(); }
	void SetNumUninitialized(int32 Count) { Items.resize(static_cast<std::size_t>(Count)); }
	T& operator[](int32 Index) { return Items[static_cast<std::size_t>(Index)]; }
	const T& operator[](int32 Index) const { return Items[static_cast<std::size_t>(Index)]; }
	template <typename P> int32 RemoveAll(P Predicate) { return static_cast<int32>(std::erase_if(Items, Predicate)); }
	auto begin() const { return Items.begin(); }
	auto end() const { return Items.end(); }

private:
	std::vector<T> Items;
};

template <typename K, typename V> struct TPair
{
	K Key;
	V Value;
};

template <typename K, typename V> class TMap
{
public:
	void Add(K Key, V Value) { Items.push_back({std::move(Key), std::move(Value)}); }
	const V& FindChecked(const K&) const { return Items.front().Value; }
	auto begin() const { return Items.begin(); }
	auto end() const { return Items.end(); }

private:
	std::vector<TPair<K, V>> Items;
};

template <typename T> class TOptional
{
public:
	TOptional() = default;
	TOptional(T InValue) : Value(std::move(InValue)) {}
	template <typename... A> void Emplace(A&&... Args) { Value.emplace(std::forward<A>(Args)...); }
	explicit operator bool() const { return Value.has_value(); }
	T& operator*() { return *Value; }

private:
	std::optional<T> Value;
};

enum class ESPMode
{
	NotThreadSafe,
	ThreadSafe
};

template <typename T, ESPMode Mode = ESPMode::ThreadSafe> class TSharedRef
{
public:
	explicit TSharedRef(std::shared_ptr<T> InPtr) : Ptr(std::move(InPtr)) {}
	template <typename U> TSharedRef(const TSharedRef<U, Mode>& Other) : Ptr(Other.Ptr) {}
	T* operator->() const { return Ptr.get(); }
	T& operator*() const { return *Ptr; }

	std::shared_ptr<T> Ptr;
};

template <typename T, ESPMode Mode = ESPMode::ThreadSafe> class TSharedPtr
{
public:
	TSharedPtr() = default;
	TSharedPtr(std::nullptr_t) {}
	template <typename U> TSharedPtr(const TSharedRef<U, Mode>& Other) : Ptr(Other.Ptr) {}
	template <typename U> TSharedPtr(const TSharedPtr<U, Mode>& Other) : Ptr(Other.Ptr) {}
	explicit TSharedPtr(std::shared_ptr<T> InPtr) : Ptr(std::move(InPtr)) {}
	T* operator->() const { return Ptr.get(); }
	T& operator*() const { return *Ptr; }
	explicit operator bool() const { return static_cast<bool>(Ptr); }
	bool operator!() const { return !Ptr; }
	void Reset() { Ptr.reset(); }
	bool operator==(const TSharedPtr& Other) const { return Ptr == Other.Ptr; }

	std::shared_ptr<T> Ptr;
};

template <typename T, ESPMode Mode = ESPMode::ThreadSafe> class TWeakPtr
{
public:
	TWeakPtr(const TSharedPtr<T, Mode>& Shared) : Ptr(Shared.Ptr) {}
	TSharedPtr<T, Mode> Pin() const { return TSharedPtr<T, Mode>(Ptr.lock()); }
	bool IsValid() const { return !Ptr.expired(); }

private:
	std::weak_ptr<T> Ptr;
};

template <typename T, ESPMode Mode = ESPMode::ThreadSafe, typename... A> TSharedRef<T, Mode> MakeShared(A&&... Args)
{
	return TSharedRef<T, Mode>(std::make_shared<T>(std::forward<A>(Args)...));
}

template <typename F> class TFunction : public std::function<F>
{
public:
	using std::function<F>::function;
};

template <typename F> class TUniqueFunction;
template <typename R, typename... A> class TUniqueFunction<R(A...)>
{
public:
	template <typename T>
	TUniqueFunction(T&& Function) : Ptr(std::make_unique<Impl<std::decay_t<T>>>(std::forward<T>(Function)))
	{
	}
	R operator()(A... Args) const { return Ptr->Call(std::forward<A>(Args)...); }

private:
	struct Base
	{
		virtual ~Base() = default;
		virtual R Call(A... Args) = 0;
	};
	template <typename T> struct Impl : Base
	{
		explicit Impl(T InFunction) : Function(std::move(InFunction)) {}
		R Call(A... Args) override { return Function(std::forward<A>(Args)...); }
		T Function;
	};
	std::unique_ptr<Base> Ptr;
};

class FTCHARToUTF8
{
public:
	explicit FTCHARToUTF8(const TCHAR* Text)
	{
		for (; *Text; ++Text)
		{
			Value.push_back(static_cast<char>(*Text));
		}
	}
	const ANSICHAR* Get() const { return Value.c_str(); }
	int32 Length() const { return static_cast<int32>(Value.size()); }

private:
	std::string Value;
};

class FUTF8ToTCHAR
{
public:
	FUTF8ToTCHAR(const ANSICHAR* Text, int32 Length)
	{
		for (int32 Index = 0; Index < Length; ++Index)
		{
			Value.push_back(static_cast<TCHAR>(Text[Index]));
		}
	}
	const TCHAR* Get() const { return Value.c_str(); }
	int32 Length() const { return static_cast<int32>(Value.size()); }

private:
	std::u16string Value;
};

inline bool IsInGameThread()
{
	return true;
}
inline bool GIsEditor = true;

class UObject
{
public:
	typedef UObject Super;
	virtual ~UObject() = default;
	virtual void BeginDestroy() {}
	void AddToRoot() {}
	void RemoveFromRoot() {}
};

class UPackage : public UObject
{
};

inline UPackage* GetTransientPackage()
{
	return nullptr;
}

template <typename T> T* NewObject(UObject* Outer = nullptr)
{
	(void)Outer;
	return new T();
}

template <typename T> class TObjectPtr
{
public:
	TObjectPtr() = default;
	TObjectPtr(T* InPtr) : Ptr(InPtr) {}
	T* operator->() const { return Ptr; }
	explicit operator bool() const { return Ptr != nullptr; }
	bool operator!() const { return Ptr == nullptr; }

private:
	T* Ptr = nullptr;
};

template <typename T> class TWeakObjectPtr
{
public:
	TWeakObjectPtr() = default;
	TWeakObjectPtr(T* InPtr) : Ptr(InPtr) {}
	T* Get() const { return Ptr; }
	T* operator->() const { return Ptr; }
	bool IsValid() const { return Ptr != nullptr; }

private:
	T* Ptr = nullptr;
};

template <typename T> class TStrongObjectPtr
{
public:
	void Reset(T* InPtr = nullptr) { Ptr = InPtr; }
	T* Get() const { return Ptr; }
	T* operator->() const { return Ptr; }
	explicit operator bool() const { return Ptr != nullptr; }

private:
	T* Ptr = nullptr;
};

enum EObjectFlags
{
	RF_NoFlags
};
#define GARBAGE_COLLECTION_KEEPFLAGS RF_NoFlags

inline void CollectGarbage(EObjectFlags)
{
}

template <typename V, typename E> class TValueOrError
{
public:
	template <typename... A>
	TValueOrError(std::in_place_index_t<0>, A&&... Args) : Value(std::in_place_index<0>, std::forward<A>(Args)...)
	{
	}
	template <typename... A>
	TValueOrError(std::in_place_index_t<1>, A&&... Args) : Value(std::in_place_index<1>, std::forward<A>(Args)...)
	{
	}
	bool HasValue() const { return Value.index() == 0; }
	bool HasError() const { return Value.index() == 1; }
	V& GetValue() { return std::get<0>(Value); }
	E& GetError() { return std::get<1>(Value); }

private:
	std::variant<V, E> Value;
};

template <typename E> class TValueOrError<void, E>
{
public:
	TValueOrError(std::in_place_index_t<0>) {}
	template <typename... A>
	TValueOrError(std::in_place_index_t<1>, A&&... Args) : Error(std::in_place, std::forward<A>(Args)...)
	{
	}
	bool HasValue() const { return !Error; }
	bool HasError() const { return Error.has_value(); }
	E& GetError() { return *Error; }

private:
	std::optional<E> Error;
};

template <typename... A> struct TValueOrError_ValueProxy
{
	std::tuple<A...> Args;
	template <typename V, typename E> operator TValueOrError<V, E>() &&
	{
		return std::apply(
		    [](auto&&... Unpacked)
		    {
			    return TValueOrError<V, E>(std::in_place_index<0>, std::move(Unpacked)...);
		    },
		    std::move(Args));
	}
};

template <typename... A> struct TValueOrError_ErrorProxy
{
	std::tuple<A...> Args;
	template <typename V, typename E> operator TValueOrError<V, E>() &&
	{
		return std::apply(
		    [](auto&&... Unpacked)
		    {
			    return TValueOrError<V, E>(std::in_place_index<1>, std::move(Unpacked)...);
		    },
		    std::move(Args));
	}
};

template <typename... A> TValueOrError_ValueProxy<std::decay_t<A>...> MakeValue(A&&... Args)
{
	return {std::tuple<std::decay_t<A>...>(std::forward<A>(Args)...)};
}

template <typename... A> TValueOrError_ErrorProxy<std::decay_t<A>...> MakeError(A&&... Args)
{
	return {std::tuple<std::decay_t<A>...>(std::forward<A>(Args)...)};
}

enum class ENamedThreads
{
	GameThread
};

enum class EAsyncExecution
{
	Thread
};

inline void AsyncTask(ENamedThreads, TUniqueFunction<void()> Function)
{
	Function();
}

template <typename T> class TFuture
{
};

template <typename F> TFuture<std::invoke_result_t<F&>> Async(EAsyncExecution, F&& Function)
{
	TUniqueFunction<void()> Run(
	    [Function = std::forward<F>(Function)]() mutable
	    {
		    Function();
	    });
	Run();
	return {};
}

class IFileManager
{
public:
	static IFileManager& Get()
	{
		static IFileManager Manager;
		return Manager;
	}
	bool DirectoryExists(const TCHAR*) { return false; }
	bool FileExists(const TCHAR*) { return false; }
	bool Delete(const TCHAR*) { return false; }
};

class FPaths
{
public:
	static FString ProjectDir() { return FString(); }
	static FString ConvertRelativePathToFull(const FString& Path) { return Path; }
	static FString ProjectIntermediateDir() { return FString(); }
	static bool IsSamePath(const FString&, const FString&) { return false; }
	template <typename... T> static FString Combine(const FString& A, const T&... Rest)
	{
		FString Path = A;
		((Path = Path + TEXT("/") + Rest), ...);
		return Path;
	}
};

class FFileHelper
{
public:
	static bool LoadFileToArray(TArray<uint8>&, const TCHAR*) { return false; }
	static bool SaveStringToFile(const FString&, const TCHAR*) { return false; }
};

class IModuleInterface
{
public:
	virtual ~IModuleInterface() = default;
	virtual void StartupModule() {}
	virtual bool SupportsDynamicReloading() { return true; }
	virtual void ShutdownModule() {}
};

class FDefaultModuleImpl : public IModuleInterface
{
};

class FDelegateHandle
{
};

template <typename... A> class TMulticastDelegate
{
public:
	template <typename F> FDelegateHandle AddLambda(F) { return {}; }
	void Remove(FDelegateHandle) {}
};

struct FEditorDelegates
{
	static inline TMulticastDelegate<bool> PreBeginPIE;
	static inline TMulticastDelegate<bool> EndPIE;
};

class UBlueprintFunctionLibrary : public UObject
{
};

class UBlueprintAsyncActionBase : public UObject
{
public:
	virtual void Activate() {}
	void SetReadyToDestroy() {}
};

class UCancellableAsyncAction : public UBlueprintAsyncActionBase
{
public:
	typedef UCancellableAsyncAction Super;
	virtual void Cancel() {}
	virtual bool IsActive() const { return false; }
};

class UTexture2D : public UObject
{
public:
	int32 GetSizeX() const { return 0; }
	int32 GetSizeY() const { return 0; }
};

struct FSoundGeneratorInitParams
{
	float SampleRate = 0;
	int32 NumChannels = 0;
};

class ISoundGenerator
{
public:
	virtual ~ISoundGenerator() = default;
	virtual int32 OnGenerateAudio(float* OutAudio, int32 NumSamples) = 0;
	virtual bool IsFinished() const { return false; }
};

using ISoundGeneratorPtr = TSharedPtr<ISoundGenerator, ESPMode::ThreadSafe>;

class USoundBase : public UObject
{
public:
	float Duration = 0;
	bool bLooping = false;
};

enum ESoundGroup
{
	SOUNDGROUP_Default
};

class USoundWave : public USoundBase
{
public:
	int32 NumChannels = 0;
	ESoundGroup SoundGroup = SOUNDGROUP_Default;
	void SetSampleRate(uint32) {}
	virtual ISoundGeneratorPtr CreateSoundGenerator(const FSoundGeneratorInitParams&) { return nullptr; }
};

class USoundWaveProcedural : public USoundWave
{
public:
	void QueueAudio(const uint8*, const int32) {}
};

class UFileMediaSource : public UObject
{
public:
	void SetFilePath(const FString&) {}
	const FString& GetFullPath() const { return FullPath; }
	virtual bool Validate() const { return false; }

private:
	FString FullPath;
};

class FImageUtils
{
public:
	static UTexture2D* ImportFileAsTexture2D(const FString&) { return nullptr; }
};

struct FWaveModInfo
{
	uint32* pSamplesPerSec = nullptr;
	uint16* pChannels = nullptr;
	uint16* pBitsPerSample = nullptr;
	const uint8* SampleDataStart = nullptr;
	uint32 SampleDataSize = 0;
	bool ReadWaveInfo(const uint8*, int32, FString* = nullptr, bool = false, void** = nullptr) { return false; }
};

struct FMath
{
	template <typename T> static T Min(T A, T B) { return std::min(A, B); }
};

struct FMemory
{
	static void Memcpy(void* Dest, const void* Src, std::size_t Size) { std::memcpy(Dest, Src, Size); }
	static void Memzero(void* Dest, std::size_t Size) { std::memset(Dest, 0, Size); }
};

class FCriticalSection
{
public:
	void Lock() { Mutex.lock(); }
	void Unlock() { Mutex.unlock(); }

private:
	std::mutex Mutex;
};

class FScopeLock
{
public:
	explicit FScopeLock(FCriticalSection* InSection) : Section(InSection) { Section->Lock(); }
	~FScopeLock() { Section->Unlock(); }

private:
	FCriticalSection* Section;
};

struct FPlatformTime
{
	static double Seconds() { return 0; }
};

struct FPlatformProcess
{
	static void Sleep(float) {}
};

struct FPlatformMisc
{
	static FString GetEnvironmentVariable(const TCHAR*) { return FString(); }
};

struct FTimespan
{
	static FTimespan FromMinutes(double) { return {}; }
};

enum class EAutomationTestFlags : uint32
{
	EditorContext = 1,
	ProductFilter = 2
};
constexpr EAutomationTestFlags operator|(EAutomationTestFlags A, EAutomationTestFlags B)
{
	return static_cast<EAutomationTestFlags>(static_cast<uint32>(A) | static_cast<uint32>(B));
}

namespace EAutomationExpectedErrorFlags
{
enum MatchType
{
	Contains
};
}

struct FDoneDelegate
{
	void Execute() const {}
};

class FAutomationSpecBase
{
public:
	virtual ~FAutomationSpecBase() = default;
	virtual void Define() = 0;

	void AddError(const FString&) {}
	void AddExpectedError(FString, EAutomationExpectedErrorFlags::MatchType, int32) {}
	bool TestTrue(const TCHAR*, bool) { return false; }
	bool TestFalse(const TCHAR*, bool) { return false; }
	bool TestNull(const TCHAR*, const void*) { return false; }
	template <typename T> bool TestNotNull(const TCHAR*, const T*) { return false; }
	bool TestEqual(const TCHAR*, int32, int32) { return false; }
	bool TestEqual(const TCHAR*, int64, int64) { return false; }
	bool TestEqual(const TCHAR*, float, float, float = 0) { return false; }
	bool TestEqual(const TCHAR*, double, double, double = 0) { return false; }
	bool TestEqual(const TCHAR*, const FString&, const FString&) { return false; }

protected:
	void Describe(const FString&, TFunction<void()>) {}
	void BeforeEach(TFunction<void()>) {}
	void AfterEach(TFunction<void()>) {}
	void LatentBeforeEach(const FTimespan&, TFunction<void(const FDoneDelegate&)>) {}
	void LatentIt(const FString&, TFunction<void(const FDoneDelegate&)>) {}
	void LatentIt(const FString&, const FTimespan&, TFunction<void(const FDoneDelegate&)>) {}
};

#define BEGIN_DEFINE_SPEC(Class, PrettyName, Flags)                                                                    \
	class Class : public FAutomationSpecBase                                                                           \
	{                                                                                                                  \
		static constexpr EAutomationTestFlags TestFlags = Flags;                                                       \
		void Define() override;
#define END_DEFINE_SPEC(Class)                                                                                         \
	}                                                                                                                  \
	;
