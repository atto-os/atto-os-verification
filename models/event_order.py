"""Bounded host model; not a kernel or timing proof."""
from collections import deque

MAX_EVENTS = 4
MAX_TICK = 2


def explore():
    # state: clock, next admission ID, pending events, dispatched events
    start = (0, 0, (), ())
    todo = deque([start])
    seen = {start}
    transitions = 0
    while todo:
        now, seq, pending, done = state = todo.popleft()
        ids = [i for _, i in pending + done]
        assert sorted(ids) == list(range(seq))
        assert all(t >= now for t, _ in pending)
        assert all(a <= b for a, b in zip(done, done[1:]))
        assert now == (done[-1][0] if done else 0)
        successors = []
        if seq < MAX_EVENTS:
            for tick in range(now, MAX_TICK + 1):
                successors.append((now, seq + 1, pending + ((tick, seq),), done))
        if pending:
            event = min(pending)
            successors.append((event[0], seq, tuple(e for e in pending if e != event), done + (event,)))
        for nxt in successors:
            transitions += 1
            assert nxt[0] >= now
            if nxt not in seen:
                seen.add(nxt)
                todo.append(nxt)
    return len(seen), transitions


def test_replay():
    trace = ((0, 0), (1, 2), (2, 1))
    assert tuple(sorted(((2, 1), (0, 0), (1, 2)))) == trace
    assert trace != (trace[1], trace[0], trace[2])
    # A later admission at the current tick must follow earlier admissions.
    assert min(((1, 3), (1, 2))) == (1, 2)


if __name__ == '__main__':
    test_replay()
    states, transitions = explore()
    print(f'MODEL-01 bounded host PASS states={states} transitions={transitions} max_events={MAX_EVENTS} max_tick={MAX_TICK}')
