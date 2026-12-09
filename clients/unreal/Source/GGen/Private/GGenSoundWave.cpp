#include "GGenSoundWave.h"

namespace
{
class FGGenSoundGenerator : public ISoundGenerator
{
public:
	explicit FGGenSoundGenerator(TSharedPtr<const TArray<float>> InSamples) : Samples(MoveTemp(InSamples)) {}

	virtual int32 OnGenerateAudio(float* OutAudio, int32 NumSamples) override
	{
		const int32 Copied = FMath::Min(NumSamples, Samples->Num() - Cursor);
		FMemory::Memcpy(OutAudio, Samples->GetData() + Cursor, Copied * sizeof(float));
		FMemory::Memzero(OutAudio + Copied, (NumSamples - Copied) * sizeof(float));
		Cursor += Copied;
		return NumSamples;
	}

	virtual bool IsFinished() const override { return Cursor >= Samples->Num(); }

private:
	TSharedPtr<const TArray<float>> Samples;
	int32 Cursor = 0;
};
} // namespace

void UGGenSoundWave::SetSamples(TArray<float>&& InSamples)
{
	Samples = MakeShared<const TArray<float>>(MoveTemp(InSamples));
}

ISoundGeneratorPtr UGGenSoundWave::CreateSoundGenerator(const FSoundGeneratorInitParams& InParams)
{
	if (!Samples)
	{
		return nullptr;
	}
	return MakeShared<FGGenSoundGenerator, ESPMode::ThreadSafe>(Samples);
}
