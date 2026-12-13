# Runpod

ggen runs the server on a Pod in Secure Cloud, named `ggen-<name>`, and leaves the data center to Runpod.

## API key

Create an API key on the [API keys page](https://console.runpod.io/user/credentials?tab=api-key) with Read and Write on Pods, and set it as `RUNPOD_API_KEY` or pass it as `runpod.apiKey`.

## Options

| Option          | CLI                       | Default | Description                                                                                      |
| --------------- | ------------------------- | ------- | ------------------------------------------------------------------------------------------------ |
| `gpu`           | `--runpod-gpu`            | —       | GPU IDs such as `NVIDIA A40`, tried in order until one can be placed                             |
| `name`          | `--runpod-name`           | random  | `[a-z0-9-]`, up to 32 characters                                                                 |
| `containerDisk` | `--runpod-container-disk` | 100     | GB of the container disk, which holds the weights                                                |
| `unusedTimeout` | `--runpod-unused-timeout` | 300     | Seconds the Pod stays once unused, at least 60. A reused Pod keeps the value it was created with |
| `apiKey`        | `RUNPOD_API_KEY`          | —       | The API key                                                                                      |

A Pod of the same name is reused when its image, GPU, disk and tokens fit; otherwise it is replaced unless in use.

## Command line

```sh
RUNPOD_API_KEY=... ggen session --runpod-gpu "NVIDIA A40" --runpod-name my-app
ggen instances list
ggen instances stop my-app
```
