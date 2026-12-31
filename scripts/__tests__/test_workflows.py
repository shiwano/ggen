import json
import re
import subprocess
import unittest
from pathlib import Path

WORKFLOWS = Path(__file__).resolve().parents[2] / ".github/workflows"


def load(path):
    out = subprocess.run(
        ["yq", "-o=json", ".", str(path)], check=True, capture_output=True, text=True
    ).stdout
    return json.loads(out)


def workflows():
    return {path.name: load(path) for path in sorted(WORKFLOWS.glob("*.yml"))}


def ancestors(jobs, name):
    needs = jobs[name].get("needs", [])
    pending = [needs] if isinstance(needs, str) else list(needs)
    seen = set()
    while pending:
        job = pending.pop()
        if job not in seen:
            seen.add(job)
            more = jobs[job].get("needs", [])
            pending.extend([more] if isinstance(more, str) else more)
    return seen


def script(job):
    return "\n".join(step.get("run", "") for step in job.get("steps", []))


def remote_actions(workflow):
    """The `owner/repo@ref` of every `uses` as actions.lock writes it, the repo in lowercase."""
    uses = [
        part["uses"]
        for job in workflow["jobs"].values()
        for part in (job, *job.get("steps", []))
        if "uses" in part and not part["uses"].startswith(("./", "docker://"))
    ]
    return {
        "/".join(path.lower().split("/")[:2]) + "@" + ref
        for path, ref in (action.split("@") for action in uses)
    }


class WorkflowsTest(unittest.TestCase):
    def setUp(self):
        self.workflows = workflows()

    def called(self, job):
        """The workflow of this repository that a job calls."""
        if "uses" in job:
            return self.workflows[job["uses"].removeprefix("./.github/workflows/")]

    def test_run_steps_default_to_bash(self):
        for name, workflow in self.workflows.items():
            with self.subTest(name):
                self.assertEqual(
                    workflow.get("defaults", {}).get("run", {}).get("shell"), "bash"
                )
                for job_name, job in workflow["jobs"].items():
                    self.assertNotIn(
                        "shell", job.get("defaults", {}).get("run", {}), job_name
                    )
                    for step in job.get("steps", []):
                        if "shell" in step:
                            self.assertEqual(step["shell"], "pwsh", step.get("run"))

    def test_downloads_are_pinned_by_sha256(self):
        download = re.compile(r"\b(curl(\.exe)?|wget|Invoke-WebRequest|iwr)\b")
        verify = re.compile(
            r"echo \"[0-9a-f]{64}  [^\"]+\" \| sha256sum -c"
            r"|if \(\(Get-FileHash [^)]+\)\.Hash -ne '[0-9a-fA-F]{64}'\) \{ exit 1 \}"
        )
        for name, workflow in self.workflows.items():
            for job in workflow["jobs"].values():
                for step in job.get("steps", []):
                    run = step.get("run", "")
                    downloads = len(download.findall(run))
                    if downloads:
                        with self.subTest(name, run=run.splitlines()[0]):
                            self.assertGreaterEqual(len(verify.findall(run)), downloads)

    def test_ci_job_needs_every_other_job(self):
        jobs = self.workflows["ci.yml"]["jobs"]
        self.assertEqual(sorted(jobs["ci"]["needs"]), sorted(set(jobs) - {"ci"}))

    def test_ci_jobs_have_a_timeout(self):
        for name, job in self.workflows["ci.yml"]["jobs"].items():
            called = self.called(job)
            for part in called["jobs"].values() if called else [job]:
                with self.subTest(name):
                    self.assertIn("timeout-minutes", part)

    def test_a_client_is_published_after_the_tests_of_ci(self):
        ci = self.workflows["ci.yml"]["jobs"]
        for name, workflow in self.workflows.items():
            language = name.removeprefix("release-").removesuffix(".yml")
            if not name.startswith("release-"):
                continue
            with self.subTest(language):
                test, *others = workflow["jobs"]
                self.assertEqual(workflow["jobs"][test]["uses"], ci[language]["uses"])
                inputs = self.called(ci[language])["on"]["workflow_call"] or {}
                self.assertEqual(
                    workflow["jobs"][test].get("with", {}).get("released", False),
                    "released" in inputs.get("inputs", {}),
                )
                for job in others:
                    self.assertIn(test, ancestors(workflow["jobs"], job))

    def test_actions_lock_covers_the_actions_of_every_workflow(self):
        lock = load(WORKFLOWS / "actions.lock")
        used = {
            f".github/workflows/{name}": sorted(remote_actions(workflow))
            for name, workflow in self.workflows.items()
        }
        hint = "run `gh actions-lock`"
        self.assertEqual(
            {k: sorted(v) for k, v in lock["workflows"].items()}, used, hint
        )
        self.assertLessEqual(
            {action for actions in used.values() for action in actions},
            set(lock["dependencies"]),
            hint,
        )

    def test_release_attests_only_an_unreleased_tag(self):
        steps = self.workflows["release.yml"]["jobs"]["publish"]["steps"]
        ids = [step.get("id") for step in steps]
        (attest,) = [
            i
            for i, step in enumerate(steps)
            if step.get("uses", "").startswith("actions/attest@")
        ]
        self.assertLess(ids.index("released"), attest)
        self.assertIn("steps.released.outputs.released != 'true'", steps[attest]["if"])

    def test_release_pushes_only_after_publish(self):
        jobs = self.workflows["release.yml"]["jobs"]
        pushes = re.compile(r"\bcrane push\b|\bgh workflow run\b|\bgit push\b")
        pushing = [name for name, job in jobs.items() if pushes.search(script(job))]
        self.assertTrue(pushing)
        for name in pushing:
            with self.subTest(name):
                self.assertIn("publish", ancestors(jobs, name))


if __name__ == "__main__":
    unittest.main()
