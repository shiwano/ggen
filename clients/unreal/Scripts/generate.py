"""Writes the plugin's types, readers and nodes of the JSON outputs from openapi.json."""

import argparse
import json
from pathlib import Path

UNREAL = Path(__file__).resolve().parent.parent
BANNER = (
    "// Generated from openapi.json by Scripts/generate.py.\n// clang-format off\n"
)

# The comments of the schemas without a description.
DOCS = {
    "Box": "The region [X0, X1) × [Y0, Y1) in an image, in pixels.",
    "Detection": "An object found in an image.",
    "TranscriptSpan": "A part of a transcript: a word, a character, a tokenizer piece or a speaker's turn.",
}
SCALARS = {
    "string": "FString",
    "boolean": "bool",
    "number": "double",
    "integer": "int32",
}
INITIAL = {"bool": " = false", "double": " = 0", "int32": " = 0", "int64": " = 0"}


def pascal(key: str) -> str:
    return "".join(word[:1].upper() + word[1:] for word in key.split("_"))


def snake(key: str) -> str:
    return "".join("_" + c.lower() if c.isupper() else c for c in key)


def article(word: str) -> str:
    return ("an " if word[0] in "aeiou" else "a ") + word


def ref_name(ref: str) -> str:
    return ref.rsplit("/", 1)[-1]


def comment(indent: str, text: str) -> str:
    return f"{indent}/** {text} */\n" if text else ""


class Generator:
    def __init__(self, schemas: dict) -> None:
        self.schemas = schemas
        # The type of each JSON output with the schema of its contents.
        self.outputs: list[tuple[str, str]] = []
        # Each struct with its comment and its fields; those a struct holds come before it.
        self.structs: dict[str, tuple[str, list[tuple[str, str, str, str]]]] = {}
        for type, ref in schemas["SessionOutput"]["discriminator"]["mapping"].items():
            event = ref_name(ref)
            media_types = schemas[event]["properties"]["mediaType"]["enum"]
            if "application/json" in media_types:
                name = event.removeprefix("Session").removesuffix("Output")
                self.outputs.append((type, name))
                self.add_struct(name, f"The contents of {article(type)} output.")

    def add_struct(self, name: str, doc: str) -> None:
        if name in self.structs:
            return
        schema = self.schemas[name]
        required = schema.get("required", [])
        fields = []
        for key in [*required, *(k for k in schema["properties"] if k not in required)]:
            property = schema["properties"][key]
            type, size = self.type_of(property, f"{name}.{key}")
            doc_parts = [property.get("description", "")]
            if size:
                doc_parts.append(f"{size} values.")
            member = ("b" if type == "bool" else "") + pascal(key)
            fields.append((member, snake(key), type, " ".join(filter(None, doc_parts))))
        self.structs[name] = (doc, fields)

    def type_of(self, schema: dict, path: str) -> tuple[str, int]:
        """The type of a property, and the number of values of a fixed array, which is flattened."""
        if "$ref" in schema:
            name = ref_name(schema["$ref"])
            self.add_struct(
                name, DOCS.get(name) or self.schemas[name].get("description", "")
            )
            return f"FGGen{name}", 0
        if "oneOf" in schema:
            branches = [b for b in schema["oneOf"] if b.get("type") != "null"]
            if len(branches) == 1:
                return self.type_of(branches[0], path)
        type = schema.get("type")
        if isinstance(type, list):
            type = next(t for t in type if t != "null")
        if type == "array":
            item, size = self.type_of(schema["items"], path)
            count = schema.get("minItems", 0)
            if count != schema.get("maxItems"):
                count = 0
            return item if item.startswith("TArray<") else f"TArray<{item}>", count * (
                size or 1
            )
        if type == "integer" and schema.get("format") == "int64":
            return "int64", 0
        if type in SCALARS:
            return SCALARS[type], 0
        raise SystemExit(f"{path}: unsupported schema")

    def types(self) -> str:
        out = [
            BANNER,
            '#pragma once\n\n#include "CoreMinimal.h"\n#include "GGenContentTypes.generated.h"\n',
        ]
        for name, (doc, fields) in self.structs.items():
            out.append(
                f"\n{comment('', doc)}USTRUCT(BlueprintType)\nstruct GGEN_API FGGen{name}\n{{\n\tGENERATED_BODY()\n"
            )
            for member, _, type, field_doc in fields:
                out.append(
                    f"\n{comment(chr(9), field_doc)}"
                    '\tUPROPERTY(BlueprintReadOnly, Category = "GGen")\n'
                    f"\t{type} {member}{INITIAL.get(type, '')};\n"
                )
            out.append("};\n")
        return "".join(out)

    def readers_header(self) -> str:
        out = [
            BANNER,
            '#pragma once\n\n#include "CoreMinimal.h"\n#include "GGenTypes.h"\n'
            '#include "Kismet/BlueprintFunctionLibrary.h"\n#include "GGenContents.generated.h"\n\n'
            "/** Reads the outputs that are JSON. */\nUCLASS()\n"
            "class GGEN_API UGGenContents : public UBlueprintFunctionLibrary\n{\n\tGENERATED_BODY()\n\npublic:\n",
        ]
        readers = [
            comment("\t", f"The contents of {article(type)} output, or empty with Error set.")
            + '\tUFUNCTION(BlueprintCallable, Category = "GGen")\n'
            f"\tstatic FGGen{name} To{name}(const FGGenOutput& {name}, FGGenError& Error);\n"
            for type, name in self.outputs
        ]
        return "".join([*out, "\n".join(readers), "};\n"])

    def readers(self) -> str:
        out = [BANNER, '#include "GGenContents.h"\n\n#include "GGenReadContent.h"\n\nusing namespace GGenDetail;\n']
        for name, (_, fields) in self.structs.items():
            out.append(
                f"\nstatic void ConvertContent(const ggen::{name}& From, FGGen{name}& To)\n{{\n"
                + "".join(f"\tConvertContent(From.{source}, To.{member});\n" for member, source, _, _ in fields)
                + "}\n"
            )
        for type, name in self.outputs:
            out.append(
                f"\nFGGen{name} UGGenContents::To{name}(const FGGenOutput& {name}, FGGenError& Error)\n{{\n"
                f"\treturn ReadContent<ggen::{name}, FGGen{name}>({name}, "
                f'TEXT("{type}"), TEXT(" is not {article(type)} output"), Error);\n}}\n'
            )
        return "".join(out)

    def actions_header(self) -> str:
        out = [
            BANNER,
            '#pragma once\n\n#include "CoreMinimal.h"\n#include "GGenRunAction.h"\n#include "GGenTypes.h"\n'
            '#include "GGenContentActions.generated.h"\n\n',
        ]
        for _, name in self.outputs:
            out.append(
                f"DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FGGen{name}Pin, const FGGen{name}&, {name}, "
                "const FGGenOutput&, Output);\n"
            )
        for type, name in self.outputs:
            out.append(f"""
UCLASS()
class GGEN_API UGGenRun{name}Action : public UGGenRunAction
{{
	GENERATED_BODY()

public:
	UPROPERTY(BlueprintAssignable)
	FGGen{name}Pin OnSucceeded;

	/** Runs a job and reads its {type} output. */
	UFUNCTION(BlueprintCallable, meta = (BlueprintInternalUseOnly = "true", AdvancedDisplay = "Formats", DisplayName = "GGen Run {name}"), Category = "GGen")
	static UGGenRun{name}Action* Run{name}(UGGenSession* Session, const FString& Kind, const FString& Inputs, const FString& Formats);

protected:
	virtual void Succeed(const FGGenOutput& Output) override;
}};
""")
        return "".join(out)

    def actions(self) -> str:
        out = [BANNER, '#include "GGenContentActions.h"\n\n#include "GGenContents.h"\n']
        for type, name in self.outputs:
            out.append(f"""
UGGenRun{name}Action* UGGenRun{name}Action::Run{name}(UGGenSession* Session, const FString& Kind, const FString& Inputs, const FString& Formats)
{{
	UGGenRun{name}Action* Action = NewObject<UGGenRun{name}Action>();
	Action->Type = TEXT("{type}");
	Action->Init(Session, Kind, Inputs, Formats, FString());
	return Action;
}}

void UGGenRun{name}Action::Succeed(const FGGenOutput& Output)
{{
	FGGenError Error;
	const FGGen{name} Content = UGGenContents::To{name}(Output, Error);
	if (Error.Code.IsEmpty())
	{{
		OnSucceeded.Broadcast(Content, Output);
	}}
	else
	{{
		Fail(Error);
	}}
}}
""")
        return "".join(out)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--openapi", type=Path, default=UNREAL.parent.parent / "openapi.json"
    )
    parser.add_argument("--out", type=Path, default=UNREAL / "Source/GGen")
    args = parser.parse_args()
    document = json.loads(args.openapi.read_text(encoding="utf-8"))
    generator = Generator(document["components"]["schemas"])
    for name, text in {
        "Public/GGenContentTypes.h": generator.types(),
        "Public/GGenContents.h": generator.readers_header(),
        "Private/GGenContents.cpp": generator.readers(),
        "Public/GGenContentActions.h": generator.actions_header(),
        "Private/GGenContentActions.cpp": generator.actions(),
    }.items():
        (args.out / name).write_text(text, encoding="utf-8", newline="\n")


if __name__ == "__main__":
    main()
