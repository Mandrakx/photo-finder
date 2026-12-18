"""Check the implementation plan and list V1 tasks available for the next run."""

import re
import sys
from collections import Counter
from dataclasses import dataclass
from graphlib import TopologicalSorter
from pathlib import Path


TASK_ID = r"(?:V2-)?[A-Z]+-\d+"
STATUSES = ("TODO", "IN_PROGRESS", "REVIEW", "BLOCKED", "PAUSED", "DONE")
PLAN_PATH = Path(__file__).with_name("implementation-plan.md")


@dataclass(frozen=True)
class Task:
    status: str
    priority: int
    prerequisites: tuple[str, ...]


def read_tasks(plan: str) -> dict[str, Task]:
    tasks = {}
    sections = re.finditer(rf"^### ({TASK_ID})\n(.*?)(?=^##? |^### |\Z)", plan, re.M | re.S)
    for section in sections:
        task_id, body = section.groups()
        record = re.search(r"^- \[([ x])\] .+ · P(\d+) · [SML] · ([A-Z_]+)$", body, re.M)
        if record is None or task_id in tasks:
            raise ValueError(f"Fiche invalide ou dupliquée pour {task_id}")
        checked, priority, status = record.groups()
        if status not in STATUSES or (checked == "x") != (status == "DONE"):
            raise ValueError(f"Case et statut incohérents pour {task_id}")
        prerequisites = re.search(r"^  - Prérequis — (.+)$", body, re.M)
        dependencies = re.findall(rf"\[({TASK_ID})\]", prerequisites[1]) if prerequisites else []
        tasks[task_id] = Task(status, int(priority), tuple(dependencies))
    return tasks


def check_plan(plan: str, tasks: dict[str, Task], v1: dict[str, Task]) -> Counter:
    graph = TopologicalSorter()
    for task_id, task in tasks.items():
        for prerequisite in task.prerequisites:
            if prerequisite not in tasks:
                raise ValueError(f"Prérequis inconnu pour {task_id} ({prerequisite})")
            if task_id in v1 and prerequisite not in v1:
                raise ValueError(f"Prérequis V2 pour {task_id} ({prerequisite})")
            if task.status == "DONE" and tasks[prerequisite].status != "DONE":
                raise ValueError(f"Prérequis non validé pour {task_id} ({prerequisite})")
        graph.add(task_id, *task.prerequisites)
    graph.prepare()

    counts = Counter(task.status for task in v1.values())
    dashboard = re.search(r"\*\*V1 uniquement\*\* \| A0 \| \*\*(\d+) / (\d+)\*\*", plan)
    reported = tuple(map(int, dashboard.groups())) if dashboard else ()
    if reported != (counts["DONE"], len(v1)):
        raise ValueError(f"Compteur V1 incohérent. Fiches validées {counts['DONE']}/{len(v1)}.")
    return counts


def main() -> None:
    plan = PLAN_PATH.read_text(encoding="utf-8")
    tasks = read_tasks(plan)
    v1 = {task_id: task for task_id, task in tasks.items() if not task_id.startswith("V2-")}
    counts = check_plan(plan, tasks, v1)
    print(f"V1 — {counts['DONE']}/{len(v1)} DONE")
    print(" | ".join(f"{counts[status]} {status}" for status in STATUSES[:-1]))
    for status in ("IN_PROGRESS", "REVIEW", "BLOCKED", "PAUSED"):
        ids = sorted(task_id for task_id, task in v1.items() if task.status == status)
        if ids:
            print(f"{status} — {', '.join(ids)}")

    ready = sorted(
        (task.priority, task_id)
        for task_id, task in v1.items()
        if task.status == "TODO"
        and all(v1[prerequisite].status == "DONE" for prerequisite in task.prerequisites)
    )
    todo = PLAN_PATH.with_name("todo-priorites.md").read_text(encoding="utf-8")
    _, marker, section = todo.partition("## Parcours visibles\n")
    if not marker:
        raise ValueError("Section Parcours visibles absente de la TODO")
    actions = section.split("\n## ", 1)[0]
    pending = re.findall(r"^- \[ \] \*\*(INT-01[45][A-Z0-9-]*)\*\*", actions, re.M)
    print("Parcours visibles ouverts — " + (" → ".join(pending) or "aucun"))
    print("Inventaire V1 hors ordre de lancement — TODO dont les prérequis sont DONE")
    for priority, task_id in ready:
        print(f"  P{priority} {task_id}")


if __name__ == "__main__":
    # UnicodeEncodeError hérite de ValueError : sans UTF-8, la console cp1252 se faisait passer pour un plan invalide.
    sys.stdout.reconfigure(encoding="utf-8")
    try:
        main()
    except ValueError as error:
        raise SystemExit(f"Plan invalide — {error}") from error
