// The requests a full-screen client sends and the answers it takes, as they
// should be. It says what the user waits for, what a write in progress holds
// back, what the screen shows as written and what changes with the account
// in use. Not a copy of today's code.
module ledger {
  type Kind = Read | Write | Ahead
  type Request = { id: int, kind: Kind, epoch: int, account: str, target: str }
  // What the last step did, for a test that replays the trace.
  type Step = { name: str, target: str, id: int }

  pure val ACCOUNTS = Set("A", "B")
  pure val TARGETS = Set("a", "b")
  pure val MAX_ID = 8

  // The account in use.
  var account: str
  // How many times the account was switched; an answer to a request sent
  // before the last switch belongs to an account no longer shown.
  var epoch: int
  // Requests sent and not answered yet.
  var out: Set[Request]
  // What the user waits for, which the spinner counts.
  var waited: Set[int]
  // Writes in progress, by the account that sent them and their target.
  var claims: Set[(str, str)]
  // Read-ahead requests a view waits for.
  var adopted: Set[int]
  // The targets read ahead since the last switch.
  var aheadSent: Set[str]
  // The writes the server took, by account and target. A write is taken
  // when it is answered, the latest a server can take it.
  var server: Set[(str, str)]
  // The targets the screen shows as written by the account shown.
  var seen: Set[str]
  var nextId: int
  var last: Step

  action init = all {
    account' = "A",
    epoch' = 0,
    out' = Set(),
    waited' = Set(),
    claims' = Set(),
    adopted' = Set(),
    aheadSent' = Set(),
    server' = Set(),
    seen' = Set(),
    nextId' = 0,
    last' = { name: "init", target: "", id: -1 },
  }

  action send(kind: Kind, t: str): bool = all {
    nextId < MAX_ID,
    out' = out.union(Set({ id: nextId, kind: kind, epoch: epoch, account: account, target: t })),
    waited' = if (kind == Ahead) waited else waited.union(Set(nextId)),
    nextId' = nextId + 1,
    account' = account,
    epoch' = epoch,
    server' = server,
    seen' = seen,
  }

  // The targets the server has as written by `who`.
  def written(who: str): Set[str] = server.filter(w => w._1 == who).map(w => w._2)

  // A thread read ahead before a write or a reload may show what they
  // changed as it was. What a view does with it is not modelled yet, so
  // neither is sent while one is out for the account shown.
  val aheadOut = out.exists(r => r.kind == Ahead and r.epoch == epoch)

  // The list is read again.
  action reload: bool = all {
    not(aheadOut),
    send(Read, "list"),
    claims' = claims, adopted' = adopted, aheadSent' = aheadSent,
    last' = { name: "reload", target: "list", id: nextId },
  }

  // One write per target and account at a time; another account's does not
  // hold this one back. A target the screen shows as written is not written
  // again, because pressing there takes the write back, which is not modelled.
  action write(t: str): bool = all {
    not(aheadOut),
    not(seen.contains(t)),
    not(claims.contains((account, t))),
    send(Write, t),
    claims' = claims.union(Set((account, t))),
    adopted' = adopted, aheadSent' = aheadSent,
    last' = { name: "write", target: t, id: nextId },
  }

  // A second write to a target its account is writing to sends nothing.
  action writeRefused(t: str): bool = all {
    claims.contains((account, t)),
    not(seen.contains(t)),
    account' = account, epoch' = epoch, out' = out, waited' = waited, claims' = claims,
    adopted' = adopted, aheadSent' = aheadSent, nextId' = nextId, server' = server, seen' = seen,
    last' = { name: "writeRefused", target: t, id: -1 },
  }

  // The thread of a target is read ahead, once per account shown and one at
  // a time; reading ahead is not waited for.
  action readAhead(t: str): bool = all {
    not(aheadSent.contains(t)),
    not(aheadOut),
    send(Ahead, t),
    aheadSent' = aheadSent.union(Set(t)),
    claims' = claims, adopted' = adopted,
    last' = { name: "readAhead", target: t, id: nextId },
  }

  // Opening a thread being read ahead waits for that answer, once.
  action open(t: str): bool = {
    val ahead = out.filter(r => r.kind == Ahead and r.target == t and r.epoch == epoch)
    all {
      ahead != Set(),
      ahead.forall(r => not(adopted.contains(r.id))),
      adopted' = adopted.union(ahead.map(r => r.id)),
      waited' = waited.union(ahead.map(r => r.id)),
      account' = account, epoch' = epoch, out' = out, claims' = claims, aheadSent' = aheadSent,
      nextId' = nextId, server' = server, seen' = seen,
      last' = { name: "open", target: t, id: -1 },
    }
  }

  // The other account is used. What the account left read is not waited
  // for any more, but its writes are, because they change the server and
  // quitting waits for them. They also hold their targets for the account that sent
  // them. The list is read at once, so the screen shows what the server has
  // for the account now used.
  action switch: bool = {
    val other = if (account == "A") "B" else "A"
    all {
      account' = other,
      epoch' = epoch + 1,
      waited' = waited.filter(id => out.exists(r => r.id == id and r.kind == Write)),
      adopted' = Set(),
      aheadSent' = Set(),
      seen' = written(other),
      out' = out, claims' = claims, nextId' = nextId, server' = server,
      last' = { name: "switch", target: "", id: -1 },
    }
  }

  // An answer is no longer waited for and lets go of its write, whatever
  // account sent it. A write's answer shows on the screen whenever its
  // account is shown, even after switching away and back, so the target is
  // not written twice. A read shows what the server has, but only for the
  // account it was sent for and not after a switch, which read the list again.
  action answer(r: Request): bool = {
    val taken = if (r.kind == Write) server.union(Set((r.account, r.target))) else server
    all {
      out.contains(r),
      out' = out.exclude(Set(r)),
      waited' = waited.exclude(Set(r.id)),
      adopted' = adopted.exclude(Set(r.id)),
      claims' = if (r.kind == Write) claims.exclude(Set((r.account, r.target))) else claims,
      server' = taken,
      seen' = if (r.kind == Write and r.account == account) seen.union(Set(r.target))
        else if (r.kind == Read and r.epoch == epoch) written(account)
        else seen,
      account' = account, epoch' = epoch, aheadSent' = aheadSent, nextId' = nextId,
      last' = { name: "answer", target: r.target, id: r.id },
    }
  }

  action step = any {
    reload,
    nondet t = oneOf(TARGETS)
    any { write(t), writeRefused(t), readAhead(t), open(t) },
    switch,
    nondet r = oneOf(out)
    answer(r),
  }

  // The spinner counts exactly the unanswered writes of any account and the
  // reads and adopted read-ahead of the account shown.
  val waitedIsCurrent = waited == out.filter(r => r.kind == Write or (r.epoch == epoch and (r.kind == Read or adopted.contains(r.id)))).map(r => r.id)
  // A claim is exactly a write in progress, by its account.
  val claimsAreWrites = claims == out.filter(r => r.kind == Write).map(r => (r.account, r.target))
  // Only the account shown adopts read-ahead.
  val adoptedIsCurrent = adopted.forall(id => out.exists(r => r.id == id and r.kind == Ahead and r.epoch == epoch))
  // With nothing out, nothing is waited for or held back.
  val idleIsClear = out == Set() implies (waited == Set() and claims == Set() and adopted == Set())
  // The screen shows as written exactly what the account shown wrote.
  val seenIsServer = seen == written(account)
  // No write is sent to a target its account has already written.
  val noRepeat = out.forall(r => r.kind == Write implies not(server.contains((r.account, r.target))))

  val invariant = waitedIsCurrent and claimsAreWrites and adoptedIsCurrent and idleIsClear and seenIsServer and noRepeat
}
