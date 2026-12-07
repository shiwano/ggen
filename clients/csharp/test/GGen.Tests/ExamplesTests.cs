namespace GGen.Tests;

public class ExamplesTests
{
    /// <summary>The C# example of LIBRARY_API.md, with its files in <paramref name="dir"/>.</summary>
    private static async Task RunExamples(GGenSession ggen, string dir)
    {
        var teapot = await ggen.GenerateAsync(new Krea2ImageGenerate
        {
            Inputs = new() { Prompt = "A white ceramic teapot.", Width = 1280, Height = 720 },
            Params = new() { Seed = 1234567 },
        });
        await teapot.Image.SaveAsync(Path.Combine(dir, "teapot.png"));

        var speech = await ggen.GenerateAsync(new Qwen3TtsAudioSpeech
        {
            Inputs = new() { Prompt = "How are you today?", Audios = [Path.Combine(dir, "voice.wav")], ReferenceText = "Good morning." },
        });
        await speech.Audio.SaveAsync(Path.Combine(dir, "speech.wav"));

        using var cts = new CancellationTokenSource();
        var progress = new Progress<GGenProgress>(p => Console.WriteLine($"{p.Status} {p.Stage} {p.Completed}/{p.Total}"));
        var steam = await ggen.GenerateAsync(new Ltx2VideoGenerate
        {
            Inputs = new() { Prompt = "Steam rises from the spout.", Images = [Path.Combine(dir, "teapot.png")], Width = 768, Height = 448 },
        }, progress, cts.Token);
        await steam.Video!.SaveAsync(Path.Combine(dir, "teapot.webm"));
    }

    [Fact]
    public async Task TheLibraryApiExamplesRun()
    {
        using var dirs = new Dirs();
        var dir = dirs.NewDir();
        File.Copy(Support.Media("voice.wav"), Path.Combine(dir, "voice.wav"));
        await using (var ggen = await GGenSession.OpenAsync(dirs.Fake(), TestContext.Current.CancellationToken))
        {
            await RunExamples(ggen, dir);
        }
        foreach (var name in new[] { "teapot.png", "speech.wav", "teapot.webm" })
        {
            var file = new FileInfo(Path.Combine(dir, name));
            Assert.True(file.Exists && file.Length > 0, name);
        }
    }
}
