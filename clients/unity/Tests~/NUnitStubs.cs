#nullable enable

namespace NUnit.Framework
{
    [System.AttributeUsage(System.AttributeTargets.Method)]
    public class TestAttribute : System.Attribute { }

    [System.AttributeUsage(System.AttributeTargets.Method)]
    public class TearDownAttribute : System.Attribute { }

    public class AssertionException : System.Exception
    {
        public AssertionException(string message) : base(message) { }
    }

    public static class Assert
    {
        public static void AreEqual(object? expected, object? actual) { }

        public static void AreEqual(object? expected, object? actual, string message, params object?[] args) { }

        public static void AreEqual(double expected, double actual, double delta) { }

        public static void AreNotEqual(object? expected, object? actual) { }

        public static void AreNotEqual(object? expected, object? actual, string message, params object?[] args) { }

        public static void AreNotSame(object? expected, object? actual) { }

        public static void IsTrue(bool condition) { }

        public static void IsFalse(bool condition) { }
    }

    public static class CollectionAssert
    {
        public static void AreEqual(System.Collections.IEnumerable expected, System.Collections.IEnumerable actual) { }
    }

    public static class StringAssert
    {
        public static void Contains(string expected, string actual) { }
    }

    public static class FileAssert
    {
        public static void Exists(string path) { }

        public static void DoesNotExist(string path) { }
    }
}
