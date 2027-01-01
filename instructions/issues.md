You are given a batch of runs, as folders under `runs/`. Find the problems that
come up in them and write each down once, as an entry that Julia and Claude can
accept or reject.

Read, for each run:

- `run.toml`: the prompt, the model, how it ended.
- `critiques/*/critique.toml`: what a critic who saw only the picture found. Each
  defect is marked `craft` or `tool`. Several critiques of one run are one
  critic asked again, so a defect they share still counts as one run.
- `painting.notes.jsonl`: what the painter wrote while painting. Notes with
  `tool_problem` are complaints about the studio. The file is missing if the
  painter wrote none.

Look at `painting.png` before you believe a defect that matters to an entry. Do
not read the transcripts.

Read the earlier entries too. If a problem is already there, add the new runs to
it and do not write it again, even if it was rejected.

An entry is one problem with one cause, as far as can be told. Join defects that
have the same cause though they show in different places, and split ones that
only look alike. Leave out a craft defect seen in a single run; keep a tool
defect even if it was seen once.

Write the entries to `runs/issues.md`, the most widespread first:

    ## Round stroke ends

    - Date: 2027-01-31
    - Kind: tool
    - Runs: 2027-01-31-101500 (critic, painter), 2027-01-31-113000 (critic)
    - Seen: what shows in the pictures, in a sentence or two.
    - Cause: what in the studio, the engine or the instructions brings it about.
      Say "not known" or "likely" when that is so.
    - Status: proposed

- Cite every run where the problem was found, by its whole id, and who found it.
- The kind is yours to judge. If you disagree with the critic's mark, say so and
  why.
- Say so if something changed since the run that may have settled the problem,
  such as a new brush, and name it.
- Do not propose solutions. Do not rank by importance or give scores.
- Every entry starts as `proposed`. Only Julia and Claude together change that,
  to `accepted` or `rejected` with the reason.

When done, check that every id you cited is a folder under `runs/` and that the
defect or note you cite is in it.
