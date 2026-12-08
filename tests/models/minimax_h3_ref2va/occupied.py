import argparse
import json
import sys
from pathlib import Path

sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from client import MODEL_DIR, reserve_cuda_memory, server
from compare import run


def main():
    parser=argparse.ArgumentParser()
    parser.add_argument("--server",required=True)
    parser.add_argument("--model-dir", action="append")
    parser.add_argument("--request",type=Path,required=True)
    parser.add_argument("--upload",type=Path,action="append",default=[])
    parser.add_argument("--report",type=Path,required=True)
    args=parser.parse_args()
    args.model_dir = args.model_dir or [MODEL_DIR]
    args.backend="cuda"
    size = 512 * 1024**2
    with reserve_cuda_memory(size):
        request=json.loads(args.request.read_text())
        runs = {}
        with server(args.server,args.backend,args.model_dir) as client:
            for file in args.upload:
                client.upload(file)
            for label in ("first","reused"):
                runs[label]=run(client,label,request)
        assert runs["first"]["sha256"] == runs["reused"]["sha256"]
        report = {"reservedBytes": size, **runs}
        args.report.write_text(json.dumps(report,indent=2)+"\n")


if __name__=="__main__":
    main()
