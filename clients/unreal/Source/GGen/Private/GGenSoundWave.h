#pragma once

#include "CoreMinimal.h"
#include "Sound/SoundGenerator.h"
#include "Sound/SoundWaveProcedural.h"
#include "GGenSoundWave.generated.h"

/** Plays interleaved float samples from the start each time and finishes at their end. */
UCLASS()
class UGGenSoundWave : public USoundWaveProcedural
{
	GENERATED_BODY()

public:
	void SetSamples(TArray<float>&& InSamples);

	virtual ISoundGeneratorPtr CreateSoundGenerator(const FSoundGeneratorInitParams& InParams) override;

private:
	TSharedPtr<const TArray<float>> Samples;
};
