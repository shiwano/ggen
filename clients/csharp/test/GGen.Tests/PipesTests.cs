namespace GGen.Tests;

[CollectionDefinition(DisableParallelization = true)]
public sealed class Serial;

[Collection(typeof(Serial))]
public sealed class PipesTests
{
    [Fact]
    public async Task ClosedSessionsLeaveNoPipesOpen()
    {
        if (!Directory.Exists("/proc/self/fd"))
        {
            return;
        }
        using var dirs = new Dirs();
        var options = dirs.Fake();
        await (await GGenSession.OpenAsync(options, TestContext.Current.CancellationToken)).CloseAsync();
        var before = Directory.GetFiles("/proc/self/fd").Length;
        for (var i = 0; i < 10; i++)
        {
            await (await GGenSession.OpenAsync(options, TestContext.Current.CancellationToken)).CloseAsync();
        }
        Assert.True(Directory.GetFiles("/proc/self/fd").Length < before + 10);
    }
}
