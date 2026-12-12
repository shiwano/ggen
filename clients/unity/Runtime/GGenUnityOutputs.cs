#nullable enable

using System;
using System.IO;
using System.Threading;
using System.Threading.Tasks;
using UnityEngine;
using UnityEngine.Networking;

namespace GGen
{
    /// <summary>Converts outputs to Unity assets. Call them on the main thread.</summary>
    public static class GGenUnityOutputs
    {
        /// <summary>A new texture with the image, read from <see cref="GGenFile.Path"/>.</summary>
        /// <exception cref="IOException">The file is missing or does not decode.</exception>
        public static Texture2D ToTexture2D(this GGenImage image, bool mipChain = false, bool linear = false)
        {
            var bytes = File.ReadAllBytes(image.Path);
            var texture = new Texture2D(2, 2, TextureFormat.RGBA32, mipChain, linear) { name = image.Name };
            if (!texture.LoadImage(bytes))
            {
                if (Application.isPlaying)
                {
                    UnityEngine.Object.Destroy(texture);
                }
                else
                {
                    UnityEngine.Object.DestroyImmediate(texture);
                }
                throw new IOException($"{image.Path}: not an image Unity decodes");
            }
            return texture;
        }

        /// <summary>A new clip with the audio, decoded from <see cref="GGenFile.Path"/>.</summary>
        /// <exception cref="IOException">The file is missing or does not decode.</exception>
        public static async Task<AudioClip> ToAudioClipAsync(this GGenAudio audio, CancellationToken cancellationToken = default)
        {
            cancellationToken.ThrowIfCancellationRequested();
            var type = audio.MediaType == "audio/ogg" ? AudioType.OGGVORBIS : AudioType.WAV;
            using var request = UnityWebRequestMultimedia.GetAudioClip(new Uri(audio.Path).AbsoluteUri, type);
            var operation = request.SendWebRequest();
            while (!operation.isDone)
            {
                if (cancellationToken.IsCancellationRequested)
                {
                    request.Abort();
                    cancellationToken.ThrowIfCancellationRequested();
                }
                await Task.Yield();
            }
            if (request.result != UnityWebRequest.Result.Success)
            {
                throw new IOException($"{audio.Path}: {request.error}");
            }
            var clip = DownloadHandlerAudioClip.GetContent(request);
            clip.name = audio.Name;
            return clip;
        }
    }
}
