# Decisions

Each section gives one decision and its reason in one short paragraph.
`cargo xtask check-sizes` checks this form. The first seven decisions are decisions of the user.

## Rust, a native app and egui

The user selected the language Rust, a native app and the GUI toolkit egui at the start of the
project. The app thus has no browser engine and no local web server between the user and the
cluster.

## A public repository with direct changes to master

The repository was private in the first phase and is public now, at `github.com/edvorg/fresnel`.
The maintainer still pushes each change directly to `master`, with no pull request. An outside
contribution comes as a pull request to `master`, which CI checks as it checks a push; a pull
request makes no release. The user decided this.

## Tests use local test clusters only

Automated tests use k3s in Docker and no other cluster. No object from a real cluster goes
into the repository. A manual verification run can use a real cluster. Such a run changes
nothing and reads no Secrets.

## Logs, the terminal and YAML editing come last

The log viewer, the terminal and the YAML editor are the last milestones. They are own widgets
with much work, and the base app must be stable before them.

## A demonstration ends each milestone

Each milestone ends with an app that the user can start, a short list of steps to try, and the
test results. The user then decides if and how the work continues.

## fresnel is under MIT OR Apache-2.0

The user chose a permissive license, so the repository can become public: MIT OR Apache-2.0, the
convention of Rust, with the texts in `LICENSE-MIT` and `LICENSE-APACHE`. Each manifest takes its
`license` from the workspace. `docs/third-party.md` names the licenses of the fonts and the crates
of others, in 24 lines. The License section adds 8 lines to the README and the pictures 19,
so its limit is 107.

## Research and prototypes stay outside the repository

The research reports and six tested prototypes are in a folder outside this repository. A
reviewer ran each prototype again and listed its defects. Code moves into the repository part
by part, with each defect of its review corrected.

## An own network layer

`fresnel-net` owns the connections. The standard kube client opened 31 TCP connections for 30
watches, and on a bad network each new connection can get no answer for seconds. The own layer
used 2 connections. It finds a silent connection with a ping, and it starts a second connect
attempt when the first is slow. With 12 percent held connections, 15.5 percent of plain
connects took 1 second or more. No hedged connect did.

## kube behind one module, with an exact pin

Only `cluster/gateway.rs` in `fresnel-core` holds kube clients. `fresnel-net` has no kube
dependency, and `fresnel-ui` uses only the object types of `k8s-openapi`. A kube upgrade thus
needs the review of one module. The kube version has an exact pin, because `fresnel-net`
replaces parts of the kube transport.

## The app runs the credential plugin

The app runs the credential plugin of the kubeconfig itself: one run at a time for each
cluster, with a time limit and a visible state. In the prototype test, the standard client ran
the plugin 3 times, and a plugin that hangs blocked it with no limit. The token stays in
memory only.

## One function starts each background task

In each prototype review, a task that ended or panicked left a state that looked good and data
that did not change. Thus `fresnel_net::task::Tasks::start` is the only way to start a task,
and `Tasks::start_thread` the only way to start a thread. Each one gives a name, a state, a
report for the journal and a restart with backoff. A lint refuses a direct `tokio::spawn` and
a direct `std::thread::spawn`.

## State goes to the UI as a copy

The UI reads a copy of each state and never holds a lock that a task needs. A slow frame thus
cannot stop a task. Data that arrives during a frame cannot change what the frame reads. In
the UI prototype, such a change caused two index errors that stopped the UI thread.

## No repeat of a write with an unknown result

After a write with no answer, the app reads the object and shows the result. A second send
could apply the change two times. The app repeats a write only after a definite refusal by the
server, with a visible state and a limit.

## No kubectl and no helper process

The app talks to the API server directly. A helper process adds a start time, a second place
for errors, and a process that can stay alive after the app. The only exception is the
credential plugin of the kubeconfig.

## Each object carries its cluster

No "current cluster" global exists. Each object, request and task carries the identity of its
cluster. Earlier tools showed the data of the first selected cluster only, or sent an action
to the incorrect cluster. With the identity in each object, the code has no default cluster to
use by mistake.

## One wrapper module for each outside UI crate

egui changes its API about each quarter. `egui_table`, `egui_tiles` and `egui_plot` each have
one wrapper module in `fresnel-ui`. An upgrade thus changes few files, and the views do not
see the outside types.

## Lints refuse an ignored error

The lint table denies an ignored result, `unwrap` and `expect`, and, in `fresnel-ui`, index
access without a check. A hidden error was the cause of data that stopped with no message in
the earlier tools. CI makes each warning an error.

## Size limits for files and documents

A source file has 400 lines or fewer, and each document has a limit. `cargo xtask check-sizes`
checks the limits in CI. A short file holds one task. A short document gets read, and a reader
finds the rule that applies.

## Fault tests on a real kube-apiserver

The tests run on k3s in Docker through a fault proxy that makes held connections, silent
connections, resets and latency. The test kit publishes only the kube-apiserver port of k3s
(6444), not the supervisor port (6443). The supervisor serves the same API with other HTTP/2
settings: a stream limit of 250 in place of 100, and no close of an idle connection. The
container has a fixed address, because k3s does not start again with a new one.

## A fake API server on real sockets

k3s cannot refuse a token for a time, send GOAWAY on order or give no answer to one path. The
fake API server of the test kit makes these faults. It uses real sockets with TLS, HTTP/2 and
HTTP/1.1, so the app runs its real network code against it. It is not a Kubernetes server: a
test sets each body and sends each watch event.

## The fault proxy waits before a reset

On the loopback of macOS, a TCP reset can be lost when data is on the way: 11 of 200 resets
in a test. The client then sees a silent connection, a different fault. Thus the proxy stops
the data, waits until the peer acknowledged all bytes, 2 seconds at most, and closes with a
reset. The proxy also delays each byte with no limit of the data rate, so a far cluster does
not look slower than it is.

## The fake server probes each idle connection

A client that closes with data on its way sends a reset, and the loopback of macOS can lose
it. The fake API server then held the connection with no end: 1 of 80 runs of a test that
stops the core during its first lists. So the server sets a TCP keepalive of 1 second on
each connection. The answer of the system to a probe for a closed socket is a reset, and
the connection ends.

## A request carries its kind

The caller sets a `RequestKind` on each request: get, list page, watch, log stream, write or
upgrade. The kind selects the connection, the time limits and gzip. The prototype read the
kind from the text of the URL. A change of that text could send a watch to the request
channel with no error. A request with no kind is refused, so a new call site cannot forget it.

## A channel connects by itself

A channel connects at its start and again after each loss. In the prototype, a channel waited
for a request, and the first request came from a watch after its own backoff. After 7 resets
in one minute, the recovery took 7.8 seconds. Now a loss counts one time, in the channel, and
a connection that was live for 2 seconds connects again with no pause. Eight resets each
recover in about 20 ms.

## A long outage costs one connect attempt each 5 seconds

In a break of 10 minutes, one cluster made 2,917 connect attempts: each channel ran a hedged
race of up to 16 attempts after a pause of 3 s at most. Now, after one minute with no connect
that worked, the channels of a cluster take turns: one attempt for each turn, one turn each 4
to 6 s. A round of the signal and a channel that connects end each wait at once.

## A raise ends the waits of the connects one time in 10 seconds at most

The detectors can tell a change each 2 s, and "Retry now" can come often. Each raise ended the
wait of each channel and started its connect again as a race. In a long outage with 3 held
channels, a raise each 2 s gave 240 rounds and 720 races in 8 minutes. Now a raise starts a
round only 10 s after the last one: 48 rounds. The first raise after a calm time acts at once.

## A raise does not give the test of a connection a new limit

After a raise, a live channel tests its connection with a limit of 3 s. Each raise started a new
test, so a raise each 2 s kept a silent connection open until the ping ended it, 15 s after its
last frame. Now a light request in progress that ends inside the limit of a test is the test,
and a silent connection ends 3 s after the first raise.

## Live means that a request got an answer

A channel is live only after the answer to a request, most often its own light request. An
API server that starts can accept a connection and close it. In the prototype, the state then
showed live 4 times for 10 ms each. The light request also proves the token after a second
HTTP 401, keeps an idle connection open, and tests a connection after a wake.

## No request before a token

A kube-apiserver ends an HTTP/2 connection after its answer to a request with no credential.
Thus a channel of a cluster with a credential plugin sends no light request while the cluster
has no token. It keeps its connection open in the state "waits for a token", and the ping
still finds a silent connection. In milestone M0, a plugin that hung for 20 seconds cost 43
connections in place of 3.

## An HTTP 401 to a light request goes to the credential

A kube-apiserver also ends an HTTP/2 connection after HTTP 401 to a token that it refuses.
With no request of a caller, only the light request can tell. On k3s, a refused token cost
51 connections in 30 seconds, and the credential showed as valid. Thus a channel reports
this HTTP 401 to the credential task and ends the connection in the clean way, so open
streams continue. The credential then shows its failure, and no channel sends a request.

## The hedge delay follows the connect time

The hedged connect covers TCP and TLS, because a held connection can stop before the first
byte of the server. The delay is 1.5 times the typical connect time of the cluster, between
150 ms and 1 second. A fixed 300 ms started two attempts for each connect to a server with a
round trip of 250 ms. A cluster with no measured time gets 200 ms and 5 attempts.

## A proof before the state "refused"

After a second HTTP 401, one small request to a path that each user can read proves the
token. If it passes, the HTTP 401 goes to its caller and nothing else changes. In the
prototype, one path with a broken trust setup stopped all requests of the cluster for 60
seconds. A proof counts for 30 seconds, so a path that refuses each token costs one small
request each 30 seconds.

## A request waits 2 seconds for the plugin

A request waits 2 seconds at most for a plugin run. Then it fails with the credential state
as its error. The plugin has a limit of 20 seconds, and a read has 10. Without the short
wait, each request would fail with its own time limit, and the cause would not show.

## The text of the plugin stays out of each log

The plugin and the login shell write text for the user, and that text can hold a secret.
`Display` and `Debug` of their errors show the failure type only. The text is in `detail()`,
which the UI reads. Thus a log line or a journal entry cannot get the text by mistake.
`fresnel-net` writes no log.

## A warm upgrade connection gets a test

An idle HTTP/1.1 connection has no ping. In the prototype, two exec calls on silent warm
connections each failed after 10 seconds. Now a warm connection answers a light request
before its use, with a limit of 1 second. One failed test drops the full warm set, and the
request uses a new connection. A wake and a network change also drop the set.

## A WebSocket of exec, attach and port forward has a loop of fresnel-net

The socket of kube-rs pings each 60 s, reads no answer and has no limit for a read; its port
forward lost the answer of a client that ended its output. Both stalled with no signal. A socket
of `fresnel-net` runs on tungstenite in its own loop: a ping after 10 s with no frame, a break
with no answer in 5 s, a bounded queue in each direction and a state with its end.

## A socket pings after 10 s with no frame, not each 5 s

Plan section 12.8 says a ping each 5 s for an exec. Each frame of the server proves the
connection, so a socket pings only after 10 s with no frame and breaks with no answer in 5 more:
a silent exec fails at 15 s, inside the 20 s of the acceptance. A terminal that shows output
sends no ping, and an idle one sends one each 10 s.

## A peer that reads nothing is no break while a channel of its cluster is live

Plan section 12.3: a write that waits for a slow pod is not a break. A ping behind a waiting write
gets no answer, so a channel that has been live since the last frame of the socket decides, at
each limit and change. A channel that connected again since does not count: a silent path ends
each old connection while new ones work. A connection that alone went silent during an upload
waits until the user closes it.

## A ping counts the data bytes before it

A pod that reads no input answers no ping, even when buffers took it: k3s took 64 MiB of input
for `sleep` and answered no ping. So a ping carries the count of the data bytes before it, and its
answer gives it back. A ping with no answer behind 64 KiB that no answer confirmed asks the path;
below that its silence is a break: a process that reads nothing first fills its pipe of 64 KiB.

## The gateway sends the handshake of an upgrade itself

The WebSocket call of kube drops the body of a refused upgrade, so the error of a container that
does not exist had the status only (terminal review, attack A4). The gateway sends the request
with the headers of `fresnel_net::Offer` and reads a refusal as each other answer, with the
message of the server. `fresnel-net` checks the answer HTTP 101 and its subprotocol.

## The status decides the end of an exec

A key that the user types after `exit` breaks the write, and the prototype then lost the exit
code that the server had sent (terminal review, attack A2). A failed write now stops the writes,
and the read goes on for the limit of an answer, so the status still arrives. The status on the
error channel is the end of the session, also when its socket breaks after it.

## The end of a socket is no end of a task

Each local connection of a port forward is a socket with a task, and the start function gives the
journal an entry for each end of a task. The task of a socket waits after its end until its owner
drops the socket: its state tells the end, and its report gives the journal an entry for an
abnormal end only. A panic still ends the task, with the report of the start function.

## A close message of the server is a clean end, also with no close_notify after it

Some load balancers end TLS with no close_notify. After a close message of the server the
protocol has ended, so the end is clean: tungstenite reads each frame in its buffer before it
reads on, and rustls gives its data before the error of the end. With no close message, such an
end stays a break: a cut of the data looks the same, and a client must not take it as complete.

## A port forward over a WebSocket has the subprotocol v4

The WebSocket form of the port forward has only `v4.channel.k8s.io`: for each port a data and an
error channel, each with the port at its start. A tunnel has one port, so one local connection is
one socket, as in the prototype; the multiplexed SPDY tunnel is a later option of plan section
12.3. Exec and attach ask for v5, which can end the input, and take v4 from a server before 1.30.

## A local listener binds its port alone, and a broken connection ends with a reset

The bind of tokio sets `SO_REUSEADDR`: macOS then gave the app the port of a program on
`0.0.0.0` (prototype, P7), and Windows lets a program take the port of the app. So the first
bind is exclusive; Linux refuses that port too, but old connections need the option. A shared
bind follows when nothing answers a connect. An abnormal end is a reset after the client took
its bytes: macOS lost 74 of 100 resets with bytes on the way.

## A forward lives in the core, and its cluster stays connected

The listener of a forward stays open during each break, also through a new connect of its
cluster: a forward is in the list of the core, not a part of its connected cluster as a log view
is, and each connect gives it the feed of the cluster. A forward keeps its cluster connected with
no selection, so a look at an other cluster keeps the tunnels of this one. A forward reads, so a
read-only cluster forwards too.

## The path of each forward is the check of its cluster

In the prototype each forward checked the path itself, one after the other, and the sixth of six
idle forwards showed a silent path after 39 s. A forward now reads the channels of its cluster,
which ping each 10 s, so each forward shows the loss at once, in 15 s, with the attempt and the
next time of the channel of requests. A tunnel has its own ping; one that breaks asks the
cluster to test its path.

## A local connection in a break waits 5 s, then gets a reset

A client that connects in a break waits for a tunnel up to `wait_secs` of `[forwards]`, 5 s, then
gets a reset, never a silent end. A tunnel that breaks resets its client too; only a clean end
of the pod ends the data. The protocol has no half close: after the end of the local input, the
tunnel stays until the pod is silent for 1 s, as kubectl does.

## A tunnel opens in the wait time, and a connection with no tunnel degrades its forward

In five fast soaks, after a reset storm or a restart, the API server held upgrade requests: each
client waited 10 s, three failed opens took 30 s, and the forward showed "active" with no page. An
open now ends after `wait_secs`, 5 s, with no port on its data channel. A connection that tried and
got no tunnel degrades the forward until a good open.

## The first bytes of the target pod end a run of failed tunnels, and no clock does

The node starts the data channel of a tunnel before it dials the port in the pod, so an open
ends no failures. They end at the first bytes of the target pod, "retry now" or a new target
pod; an other pod counts for nothing. With an end 30 s after the last one, a refused port showed
"active" to clients further apart. The state gives the age of the last failure, so an idle
forward looks old.

## A failed accept of a forward pauses, and the journal counts the failures

An accept that fails, for example with too many open files, fails again at once. A warning each
100 ms pushed each other entry out of the journal. The next accept now waits 100 ms, doubled
after each failure in a row to 2 s, and the journal gets the first failure at once and the later
ones in one entry a minute, with their count.

## A forward has a limit of open local connections

Each local connection holds a tunnel and an upgrade connection (TCP and TLS) to the API server
(design rules 3 and 12). Above `connections` of `[forwards]`, 64 by default, a new client gets a
reset at once. The journal gets the first reset at once and the later ones in one entry a
minute, as for a failed accept: a client can connect again in a loop.

## Saved forwards are tables of config.toml

The plan named a file `forwards.toml`. The settings view of M8 edits `config.toml` and keeps its
comments, so each saved rule is a table of `[forwards.saved]`, one for each target and cluster.
`start_saved` of `[forwards]` starts them with the app. A fixed local port never changes: a port
in use is the state "failed" with the program that holds it, and a start binds it again.

## The login shell starts from the process environment

The login shell runs one time, with the environment of the process as its start. Its profile
then decides which values stay, as in a terminal. The resolve returns when the dump is
complete, and it kills the process group: a profile can end slowly or leave a process. Fixed
folders such as `/opt/homebrew/bin` always go to the end of `PATH`.

## A child process starts with posix_spawn, not with a fork

A fork runs the fork handlers of the system libraries in the child. On macOS, the handler of
libnotify killed the child when an other thread made its first call into libnotify at that
moment. `posix_spawn` runs no code of the app in the child. Its flags give the new session
and, on macOS, only the three descriptors of the child, so no pipe of one start reaches the
child of an other start (M0: a spawn waited 600 s).

## The kill of a process group repeats until the group is empty

A process that a member of a group starts at the moment of a kill is not in the group yet,
and the kill does not reach it. The command of the exit hook of a login shell stayed for this
reason after 2 of 12 test runs. Thus the process module kills the group again after it
collected the first process, until the system reports a group with no process.

## A child that drops before its end is collected at once, and its group ends

The drop of a run kills its process group. Before, only a later child collected the killed
child, so the last plugin of a stopped core stayed a zombie. Now a thread of the blocking pool
waits for its end and then repeats the kill of the group, as a stop does: one kill missed a
new process in 70 to 128 of 320 test drops. It is not a task of `Tasks`: a drop has none.

## hyper runs inside the task of the channel

hyper gives the socket loop and the future of each request to an executor. The executor of
`fresnel-net` hands them to the task of the channel. Thus no task starts outside the start
function, and the drop of a connection ends each of its streams. After GOAWAY, the task keeps
the old connection until its open streams end.

## A request that a dropped connection took with it tells why

The task of a channel drops a connection after a failure, a reset or a light request with no
answer, and hyper ends each request on it with "dispatch task is gone: runtime dropped the
dispatch task". That reads as a fault of the app; a soak showed it in each store. The task
notes the reason before the drop, and such a request gets "the connection ended before the
answer" with that reason.

## The stream budget fits into the windows

The windows are fixed: an adaptive window lets one body that nobody reads stop each other
stream. The stream budget is the smaller of 70 percent of the server limit and one less than
the count of stream windows that fit into the connection window. The test of a connection
needs that room. In the prototype, 70 unread bodies of 1 MiB stopped a channel with a window
of 64 MiB, and its state stayed live.

## An own reader for the kubeconfig files

The kubeconfig loader has its own types for the file format and reads YAML with `serde-saphyr`.
It does not use the loader of kube, so a kube upgrade cannot change which clusters and
credentials the app sees. The app controls each rule. An entry with no body stays in the list
with its error. A name in two files gives a problem line. The error of a broken file has
only the position: the file can hold a key.

## KUBECONFIG and the default file are one list

`kubectl` reads `~/.kube/config` only when `KUBECONFIG` is not set. The app reads the files of
`KUBECONFIG` and then `~/.kube/config` as one list, in which the first file wins. A desktop app
shows all clusters of the user, and a project file in `KUBECONFIG` must not hide the other
clusters. The value comes from the login shell, because a program that starts from Finder has
no `KUBECONFIG`.

## An entry that the app does not support is an error

A kubeconfig user with a static token, a password, an auth provider or a user to act as shows
as not usable. The same holds for a cluster with a proxy, with no certificate authority or
with no check of the server certificate. A connect with less than the entry asks for would
act as a different user or trust a different server. The error names the entry, so the cause
shows in the cluster list.

## The gateway reads each answer itself

The gateway uses the kube client for the send and for the WebSocket handshake only. It checks
the status and reads the JSON itself. The request functions of kube write the body of a bad
answer to the log, and that body can be a Secret. The watch function of kube gives a bad
status as the first event, so a watch would show as live too early. A gateway error for
bad JSON gives the position only.

## The kube client keeps one task of its own

kube keeps its service in a `tower` buffer, and the buffer starts one task with a direct
`tokio::spawn`. It is the one task outside the start function. It only hands each request to
the service of the gateway. That service is always ready, and its call only builds a future,
so the task ends only when the last handle of the client drops. A request runs in the task
of its caller, where the time limits of its kind apply.

## The fate of a failed write is on the safe side

A failed write tells its fate: not sent, refused or not known. The app can send again only
after "not sent". A refusal is an answer with a status below 500. A status of 500 or more
counts as not known, because a server can fail after it stored the object. A network error
and a timeout also count as not known: the connection layer does not tell yet if the request
left.

## One connect of a cluster at a time

The registry runs one connect at a time, and a second caller gets the connections of the
first. In a test, 8 threads that connected one cluster at the same moment started it 8 times:
up to 24 connections in place of 3. Each start runs the plugin of the user, and a login plugin
can open a browser window. A connect has its own lock, so a reader of the states never waits
for a connect.

## Each read of the gateway has a size limit

The gateway holds at most 1 GiB of one answer, 32 MiB of one watch event and 1 MiB of an
error body. More is an error. A list of 10,000 pods in one page has about 300 MiB, so a good
answer is far below the limit. Without a limit, one broken answer could use all the memory of
the app.

## The doctor measures with the code of the app

The `doctor` command uses the login shell resolve, the kubeconfig loader, the hedged connect,
the channels and the gateway of the app, so its numbers hold for the app. Each connect sample
closes after the TLS handshake, and the only request is `GET /version`. A run on a real
cluster thus reads no object. For the idle close time, the channels for log streams send no
light request. The text of a plugin shows at the terminal only.

## The doctor counts an idle close from the start of its wait

A channel can be on a later connection when it is live, for example after a reset during
the start. That loss is not the close of an idle connection. Thus the doctor compares with
the connections at the start of its idle wait. With no token, it does not wait for the
channels: a channel sends no request then and is never live. With no HTTP/2 connection, it
takes no sample and starts no session.

## A view is a function of a copy of the state

A view gets a copy of the state of the core and returns the commands of the user. It holds no
handle to the core, so it can start no network work and read no file. A test builds the copy
of each state by hand and needs no network and no window. A command runs in the task of the
core, because a connect reads certificate files.

## The core starts after the window is open

`Core::new` starts no task, reads no file and opens no connection. The window calls
`Core::start` when it exists, and gives the function that asks for a repaint. Thus a slow
login shell or a network with no answer cannot delay the first frame. Until the list of
clusters is complete, the window tells how far the start is.

## A cluster has one state

The status bar and the journal show one state for each cluster: off, failed, connecting, live,
no connection or no credential. A failed credential wins, because the channels stay live only
for the rest of the life of the old token. A channel that waits for the first token of the
plugin counts as connecting: it has a connection, and the cluster cannot do work yet.

## The selection at the start is the selection of the last run

The core writes the selected clusters to `state.json` after each change by the user, and
selects them again at its start. With no state file, it selects the current context, as
`kubectl` does. It never connects each context by itself: a connect runs the credential
plugin, and a login plugin can open a browser window. A saved cluster that no kubeconfig
file has stays in the file, because a kubeconfig file can be absent for one run.

## The app does not write over a state file that it cannot read

A state file with a different version number, with a key that this version does not know or
with broken JSON can be the file of a newer version of the app. The journal tells the problem
with its line and column. The app starts as with no file and does not save its state in that
run. Each write goes to a new file that then gets the name of the state file.

## The core reads files on the threads for blocking calls

The task of the core reads the kubeconfig files and the certificate files with
`spawn_blocking`. A read can wait for a slow disk. A thread of the runtime that waits holds
the tasks that it woke, and it can leave the timers and the sockets with no thread. Tests with
a pipe in place of a file prove that the window gets its wake and that a second cluster
connects during the read.

## The stop of the core is final

The stop can come while the task of the core holds the result of a read, and the task stops
only at its next wait. Thus the task reads the phase of the core under the lock of the state
before it gives contexts to the registry and before it keeps a monitor. A stopped core starts
no task again and drops each command.

## A reload keeps the clusters of a file that does not load

"Retry now" for a cluster whose connect did not start loads the kubeconfig files again. The
user edits a file at that time, so a syntax error is probable. A file that exists and does
not load keeps the clusters that it gave before, with their connections, and the journal
tells the problem. A file that is absent gives no cluster, as for `kubectl`.

## The journal writes its log line at once

The journal gives each entry to its sink in the task that made the entry, and the log file
writes the line at once. A writer task with a queue would lose the last lines at a crash, and
those lines tell the cause. The sink has its own lock, which also puts the entries of two
tasks into one sequence. The lock of the list in memory is a different one, so a frame never
waits for the disk.

## The panic hook takes no lock of the app

A panic writes a report file with the version, the thread, the place, the message and the
backtrace. The hook does not write to the journal: the thread that panics can hold the lock
of the journal, and the hook would wait for it with no end. One run writes 20 reports at
most, because a task that panics at each start would fill the disk. The next start tells
how many reports the log folder has.

## One process, by a lock of the system

Two processes of the app would write the same settings files and bind the same local ports.
The app takes a lock of the system on a file of its data folder and writes its process id
into the file. The system frees the lock when the process ends, also after a crash, so an old
file cannot stop a start. A debug build has its own folders and thus its own lock.

## The quit sequence runs in the exit call of eframe

After a quit of the system, such as at a log out, macOS ends the process, and the call that
runs the window does not return. Thus the quit sequence runs in `on_exit` of eframe, and one
more time after the window call for each other end. Only the first run does something. It
stops the tasks of the core, closes each connection, ends a plugin that runs, ends the runtime
and syncs the log file.

## The activity against App Nap permits system sleep

macOS slows the timers of an app with a hidden window. A keepalive ping would then be late,
and a silent connection would show late. While a cluster is selected, the app holds an
activity of the type "user initiated, idle system sleep permitted". It keeps the timers
exact and does not keep a laptop awake. The wake detector handles the sleep of the system.

## The icon is drawn by code

The icon of the app is a Fresnel lens from the front: some rings on a dark tile. A function
of `xtask` draws it at each size, so the repository holds no image file and a change of the
icon is a change of some numbers. `iconutil` of macOS makes the icon file from the PNG files,
so the format of that file is not code of this repository.

## The install keeps the folder of the app

`cargo xtask install` makes and signs the bundle in a folder inside the destination folder.
One rename moves the `Contents` of `Fresnel.app` into that folder, and one more moves the new
`Contents` into `Fresnel.app`; the earlier contents then go away, as the releases have each
version. The Dock finds an app by the identity of its folder: after an install that renamed
`Fresnel.app`, the Dock started the earlier version. The signature is ad hoc: Apple silicon
starts only signed code.

## The test of the program starts itself as a child process

The window cannot run in a test. Thus the program is a library with a small `main`, and its
test runs the part before the window. The app must work with the environment of Finder, so
the test program starts itself again with `env -i`. The child reads its own process
environment, as `main` does. A flag of the app for a start with no window would be a
function that only tests use.

## A lint refuses a lock in the head of a branch

A lock guard in the head of `if let` or `match` lives to the end of the body. In the app
core, such a guard held the lock of the state across a read of the kubeconfig files, and a
frame of the UI would wait for that read. The tests did not see it. The lint
`significant_drop_in_scrutinee` now refuses this form in each crate, and the code copies the
value in a statement of its own.

## One list of the kinds, with a typed identity

`kinds/list.rs` has one line for each kind: its identity, its tier and its object type. A
`Kind` is a value of an enum, so no code compares the text of a kind. The line gives the API
path from the constants of the object type. The sequence of the list is the priority of a
kind for its first list. Each later part of a kind, such as its columns, has this one place
to grow from.

## Tier B stores ask the server for the metadata form

The store of a tier B kind asks for `PartialObjectMetadata`, so the data of a Secret never
arrives in the app. `kubectl apply` puts a copy of the object into an annotation, and the
server sends annotations also with the metadata form: 61 values in the cluster of the
prototype. Thus each store removes that annotation and `managedFields` from each object.
`managedFields` were 56 percent of a pod in memory.

## A store follows the state of its channel

One task for each cluster publishes a small copy of the channel states. A store sends no
request into a connection that is gone, counts no failure for it, and starts again at the
moment the channel is live. It is not live while no channel for watches is live. In the
prototype, the last store was live 26 seconds after the network returned. On k3s, each
store is live 0.1 seconds after the channel found a silent connection.

## A watch that worked starts again with no pause

A watch that gave an event or stayed open for one second did work. When it ends with an
error, the next watch starts at once: the usual cause is the loss of the connection, and the
channel counts that loss one time. Only a second failure with no answer between gets a
pause. The loop of the prototype counted each reset. After 7 resets in one minute, one
reset cost 17.7 seconds of old data.

## A store stays live while the renewal of its watch starts

The server ends each watch after 60 to 90 seconds, and the next one starts at once after
the last version. The store stays live in that time: with a state for each such end, each
view would mark its rows each minute with no fault. The start has a time limit of 10
seconds, and a silent connection shows through the channel. Each other start of a watch
is a state: after a list, a failure or a wait.

## A complete list or a watch that worked ends the count of failures

The count of failures ends at a complete list and at a watch that worked. One good page
does not end it: on the fake server, a list that failed at its second page each time started
again each 100 ms, with all its pages. The good status of a watch does not end it: a server
can end each stream at once. The pause grows to 3 seconds, with the jitter of each other task.

## Only the first list of a store has the priority of its kind

Four lists of a cluster run at the same time. The first list of each store gets its slot in
the sequence of the kinds, so the kinds that each view needs are ready first. Each later list
waits in the sequence of its request. With the priority of its kind for each list, eight
kinds whose lists got no answer held the four slots for all time on the fake server, and no
other kind got its first list.

## After a lost connection, a store checks that the cluster did not go back

A restored or new cluster takes a watch from a version that it does not have yet and sends
nothing: after a recreate of k3s, a soak saw stores "live" with old objects. After a lost
connection, a list of one object gives a new list when its version is older than the cursor,
or when its object has the name of one of the store and an other UID: a new cluster can pass
the cursor first.

## The UID of kube-system tells that the cluster is an other one

A new cluster can pass the checks of each store: its version past the cursor, its first object
with no namesake in the store. So a task of each cluster reads the UID of the Namespace
kube-system, which a cluster keeps for its life, after each new connection. An other UID, or
none after one, gives the cluster a new number, and each store lists again. A user who cannot
read that Namespace gets no such check.

## No store is live after a lost connection before the check of its cluster

In a 24-hour soak, a store resumed its watch on a new cluster and showed "live" with old
objects for 20 s, while the read of kube-system was on its way. Each read covers the
connections that opened before it. A watch on a connection newer than the last list or check
of its store waits for such a read ("checks the cluster"): a store in a pause need not see a
connection go. A lost connection adds the version.

## A second HTTP 410 gives a pause

After HTTP 410, only a new list gives the current objects, and the first one starts at once.
A good list does not end a sequence of HTTP 410: a server that gives a list and then HTTP 410
to each watch would get a new list with no pause, with no end. Only a watch that worked ends
the sequence. The same holds for the token of a list page that the server no longer has.

## The generation of a store changes only with its objects

A reader computes its rows again only for a new generation. Thus a state, a bookmark, an
event with a known version and a new list with no change keep the generation. Two copies of
an object are the same when UID and resource version are equal. A new list keeps the
allocation of each object with no change. In the prototype, each new list was a new
generation, so each view computed all again after each reconnect.

## A pending change is a comparison, not a mark in the store

After a write, the object shows "change pending" until its watch event arrives. The answer
to the write gives the UID and the resource version of the object, and
`Snapshot::is_pending` compares them with the object of a snapshot. A mark in the store
would need a second writer, and a mark that no event removes would stay for all time. The
versions of a kube-apiserver are numbers. For a version that is not a number, the answer
is "not pending".

## Tier A stores keep the full object

The first version keeps the full typed object of each tier A kind: 30.8 KB for one pod in
the prototype, and about 1.8 GiB for four clusters with 10,000 pods each. The slim pod
type of the prototype has 5.4 KB. A store takes each object type with the trait `Object`,
so a slim type can replace the full one for a large cluster with no change of the watch
loop.

## Readers hold a published state as a copy of one pointer

`published::Publisher` gives a state to its readers. A read copies one pointer and never
waits for the task. The last holder of an old snapshot frees it: 22 ms for 10,000 pods that
changed, more than one frame. Thus a reader gets a `Held` value. Its drop moves its one
pointer into a bin, which one worker thread empties. With a second pointer for the bin, the
reader could be the last holder. The bin has a limit.

## A fault of a store task shows as a state of the store

A store whose task ended showed "live" in the prototype, with objects that did not change.
The task of a store catches a panic of its loop, publishes the state "internal error" with
the message, and lets the panic go on to the start function, which writes the report and
starts the task again. The new run keeps the objects that the readers see and starts with a
list, because the run before can have lost an event.

## The state of a refusal stays until an answer

A store that the server refused with HTTP 403 or HTTP 404 asks again with a list, each 60
seconds or each 10 minutes, and at the signal of the cluster. The state "forbidden" or "not
supported" stays during such a try, so a view does not show each attempt. A watch that the
server refuses after a good list also gets a new list: the objects of the store are old then.

## The store of the Events has a maximum count

Events were 32,000 of 47,000 objects in the cluster of the prototype. A setting selects all
Events, warnings only or no store, and the store keeps 20,000 at most. The oldest Event by
its creation time leaves first, and the snapshot counts each object that left. For warnings
only, the server selects with a field selector, so the other Events never arrive.

## The loop reads from a source that a test can script

The watch loop knows two requests, a list page and a watch, behind the trait `Source`. The
app gives a source that sends them through the gateway. A test gives a source with a script
and uses paused time, so it sets each answer of the server and asserts each time exactly:
the stall limit, each pause and the batch of 30 ms. The connection states come the same way,
as a value that a test sets.

## The fault proxy drops a held connection that its client closed

In a freeze, a new connection gets no answer, and the app closes each connect attempt at
its time limit. On a real network, nothing of such an attempt reaches the server. Without
this rule, the end of a break of 10 minutes gave the server about 2,900 connections at one
moment, each one with a client that was gone. The time to recover after the break would then
be a property of the proxy.

## The breaks of the acceptance run at the same time

The acceptance asks for breaks of 30 seconds, 2 minutes and 10 minutes. The test starts
three apps before one k3s cluster, each one behind a fault proxy of its own, and runs the
three breaks at the same time. Thus the test needs 11 minutes and not 13. Each app has its
own connections and stores, so no break changes the result of the other ones.

## The k3s helper starts a new container when k3s ends at its start

On a CI runner, k3s sometimes ends some seconds after its start, when a second cluster
starts at the same moment: its kubelet finds the cgroup `kubepods` with no controller. A new
container starts well. Thus the helper makes a new container for a k3s that ended by
itself, 3 times at most, and each such end is a line of the test output. A restart of a
cluster gets no second attempt: the cluster has data.

## k3s runs with 4 threads of Go

Go gives k3s a thread for each CPU of the Docker VM. On a Mac with 18 CPUs and other work,
the threads of k3s waited for each other in the kernel: a start took minutes or ended in a
panic, and the soak had more outages than minutes of the app. With `GOMAXPROCS=4`, a start
takes 15 to 20 s on that Mac.

## An index follows its stores by the differences of two snapshots

The task of an index compares the last snapshot that it read with the current one, and
applies each difference. A reader can miss an event, and a difference of two snapshots
cannot lose a change. Its cost follows the count of the changes: the map shares each part
with no change, and two entries are equal when they are one allocation. A new status of a
pod changes no relation, so it gives no new value of the index.

## The first relations of an index after a restart get a new number

The task of an index that starts again builds each relation from nothing. It cannot compare
them with the relations of before the fault: an object that left a store in the pause gives
no difference. Thus the first value of that run always has a new generation, and a view
that computes again only for a new number never keeps an object that is gone.

## Each answer of an index tells its basis

The prototype gave "no pods" before the pod store had its first list. Thus a snapshot tells
when its store had a complete list, and each answer of an index carries a basis: current,
old, not loaded or not followed. The basis reads only the stores behind that answer. A user
who cannot list Jobs still gets a good answer for the pods of a Deployment.

## The walk below an owner visits each object one time

The API server takes two Jobs that name each other as their owner. In the prototype, the
walk from an owner to its pods never ended for them, and a view that asked would stop the
app. The walk keeps the set of the UIDs that it visited. The scene of the cluster test has
such a pair of Jobs, so the fixture of the unit tests has it too.

## The Pod status text is the rule of the API server

`kubectl get pods` prints a table that the API server makes. The app ports that function,
`printPod` of Kubernetes 1.33, step by step and in its sequence, so a later version is easy
to compare. A unit test holds each pod of the fixture equal to the recorded output of
kubectl. A cluster test compares the app with kubectl and with the table of the API, for
one resource version of each pod.

## A health value reads the object alone

The health value of an object has no clock and reads no other object. A row of a table
then changes its value only with its own object, and a unit test needs one object. The
price: a value cannot tell that a state takes too long. An object on its way is
"progressing" until the object itself tells a fault, for example the deadline of a rollout.
The pods of a workload carry the other faults.

## The fixture of the unit tests is a copy of a scene on k3s

No object of a real cluster goes into the repository, and an object written by hand has
only the fields that its writer knows. Thus one cluster test creates a scene on k3s with
one object for each relation and each state, waits until it is at rest, and can write each
tier A object and the output of kubectl to `fixtures/k3s`. The unit tests of the indexes,
the Pod status text and the health values read these files.

## The Event index finds an Event with no UID by the name

An Event names its object with a UID, and an other object with the same name has an other
UID. The kubelet writes the name of its node in the place of the UID. Thus the index has
two relations: by the UID, and by kind and name for an Event with no UID of the API. An
Event of an earlier pod with the same name then stays out of the answer for the new pod.

## The reference index needs no store of ConfigMaps and Secrets

A pod names its ConfigMaps, its Secrets, its ServiceAccount and its Node by name. The index
maps that name to the pods, so "used by" needs only the store of the pods, and no store
holds a value of a Secret. A reference to an object that does not exist is in the index
too: a missing ConfigMap is the reason why a pod cannot start.

## The kubelet of the test cluster has no limit for image pulls

A kubelet refuses each image pull above 5 in one second. A scene that starts 20 pods at
once then had some pods in `ErrImagePull`, a different set in each run, and the pods of k3s
itself too. The k3s helper sets `registry-qps=0`, so the state of a scene depends on its
manifest only.

## A list ends when a page names the token of its own request

A server that gives the token of a request back as the next token would get that request
again with no pause and with no end. The page type has the one function that takes the next
token and refuses this one. The list of a store and the read of the Events of one object
use it, so the rule holds for each list in pages.

## The core runs the stores of each connected cluster

The app core starts the stores and the indexes of a cluster with its connections and stops
them with the disconnect. Its view gives the Pod snapshot and the Event index as copies of
one pointer. Stores that do not start are a connect that failed: a connected cluster with
no stores would show an empty list in place of an error.

## New data does not stop the computation of rows

In the UI prototype, each new snapshot stopped the sort in progress. With snapshots faster
than the sort, the table got no rows at all. Here the worker thread ends each computation,
and its mailbox holds the newest request only. A new sort or filter stops a computation,
because its rows have no use. Each result carries the query and the data number of its
request, and the table drops a result of an older query.

## A request for rows stays in the mailbox until its rows are there

In the UI prototype, a worker thread that ended left a table that showed "updating" with no
end. Here the thread is a task of the start function. After a panic, the journal has a
report, the thread starts again and finds the request of the panic in the mailbox. The table
reads the state of the task and shows the reason next to the rows from before the fault.

## The selection holds objects, and a difference of snapshots removes them

The cursor and the selection of a table hold the identity of an object, never a row
number. The Pods view compares the snapshot of each frame with the one before, as an
index does: the cost follows the count of the changes. A pod that left its store leaves the
selection, and a new pod with the name of an old one is an other object.

## The identity of an object has its name and its UID

An `ObjectId` is the cluster, the namespace with the name, and the UID. The UID tells a new
object with the name of an old one from the old one. The name is a part too: with the UID
alone, two pods that a server gave no UID were one object, and a click on one of them
opened the panel of the other one, as a deleted pod.

## A click on older rows selects no object that went away

The rows on the screen are older than the stores while the worker computes, and the view
removes a deleted pod from the selection one time, at its change. A click on the old row of
such a pod selected it again, with no end. So a table keeps the objects of its last
request. After a click or a key on older rows, it asks its model for each selected row if
the objects still have it.

## A view that is not painted holds no rows

While the window showed some other page, the Pods view kept its rows and the snapshots of
its last frame, so old pods stayed in memory for that time. The shell now tells the view
that it is not painted. The view gives its rows to its worker thread, empties the mailbox and
drops its snapshots. Its selection and its panel go too: no frame would remove a pod that
goes away. A hidden window is no such case yet.

## The freshness mark comes from the state of the store at the paint

A watch that stops changes no object, so the worker computes no rows for it. Thus the mark
of a row is not a part of the row: each frame reads the state of the store of each cluster,
and the next frame after a fault shows the mark and the note. A row with the mark has no
state color, because its state is not a state of now.

## The detail panel reads its pod in each frame

In the UI prototype, the panel built its data one time and showed a deleted object with each
button. Here the panel finds its pod in the snapshot of each frame. A pod that a store with
a complete list does not have shows as deleted, with its last state. A store with no complete
list does not know its pods, so the panel says "not loaded" then.

## A view cuts a text of a cluster before its layout

The API gives most texts of an object no limit of their length. Measured in a release
build: a status reason of 1 MB cost a frame of 63 ms each time its row came into view, and
2,000 annotations cost two frames of 20 ms. So a cell lays out 400 characters at most and
the panel 240 of one value, with a mark. The panel draws the first 100 labels and
annotations and counts the rest.

## The namespace filter lists the namespaces of the pods

The filter of milestone M1 is in the bar of the Pods view, and its menu has each namespace
with a pod: the worker collects them with the rows. So the filter needs no store of the
Namespaces. A namespace of the filter stays in the menu when its last pod goes away. The
filter moves to the top bar with the tables of the other kinds.

## The limit of a frame time holds in a release build

A debug build runs the steps of the time tests and checks no time. CI runs them in a release
build, one at a time. The limits 16 ms and 50 ms hold on the Mac on which they were set. A
shared runner is slower and less steady, so each runner has limits of about twice its longest
time. A frame time that grows with the size of an object is a defect, not a slow runner.

## A time test runs its scene again before it fails

A shared runner stops a test now and then. Single frames of 53 to 82 ms failed the macOS job of
master three times, in steps whose median frame took 2 to 6 ms. So a step over its limit runs
its scene again, and fails only when it is over its limit in that pass too. Slow code is slow in
each pass. A percentile would hide a single long frame of the code.

## A window test presses one time where the frame of the move has the node

kittest gives each event of a click a frame of its own, and egui gives the press to the widget
that the frame of the move had under the pointer. A note above a table that went away in that
frame moved the rows, and a press of a test on Windows missed. So `click_until` moves until that
frame has the node at the pointer, and presses one time: a press that opens nothing fails.

## The rows of a table stay under the pointer

egui gives a press to the widget that the frame before had at the pointer, and a person aims at
an earlier frame. A note above a table comes or goes away with its store: the rows moved, and a
click opened another row. So the table keeps its top while the pointer is over its rows that
show, or a press on them lasts, until a key moves the cursor. A new note covers the top rows.

## The place of a note over a table is painted again after the table

A table that keeps its top under a new note cuts each title, row and cell to the place below the
note. The scroll area of `egui_table` still paints its scroll bar and its fades from the top of
the table, over the note. So after the table, the frame paints the background and each shape
that it painted at the place of the note before the table again, cut to that place.

## A row takes a press with the identity of its object

`egui_table` numbers the rows on the screen, and egui gives a press, its click and an open menu
to the identity of a widget. With the row number as that identity, rows that the worker sorted
between a press and its release gave the click, or the action of an open menu, to the object
that came to the row. The widget of a row now has the identity of its object.

## The dock is a panel until the user can move a tab

Milestone M1 has two tabs below the center. A panel of egui with a tab bar draws them, and
the user changes its height with the pointer. `egui_tiles` comes with the tabs that the user
can move to some other place. Then `shell/dock.rs` wraps it, and no view changes.

## A filler after the last column takes the free width

In M1 the Name column took the free width. A drag that made some other column wider took
the same width from Name: the edge stayed, the columns moved the other way, and each frame
of the drag added more width. Now no column of a model takes the free width: a drag changes
one column, and its edge stays at the pointer. A filler without a title takes the rest, and
a narrow table scrolls to the side.

## The filler holds the place of a scrolled table

At the right end of a narrow table, a narrower column made the content narrower than the
place on the screen. The scroll area then moved each column to the right, the edge stayed
away from the pointer, and each frame took more width. Now the filler keeps the width of
the place that the last frame showed. It never makes the content wider than before, so a
scroll to the right cannot add width without an end.

## The state file keeps the widths and the columns that the user gave to a table

Version 3 of `state.json` has the layout of each table that the user changed: the width of
each column that differs from the width that its table gives, in whole points, and each
column that the user showed or hid, by the title of the column. A title that the table does
not have changes nothing. The app reads the files of versions 1 and 2 too.

## A table saves its widths after a drag and reads the saved ones one time

A drag changes a width in each frame. The table sends `SaveTable` when no pointer button is
down, so the core writes the file one time for each drag. The table takes the saved layout one
time, after the core read the file. A later layout of the core only repeats the commands of
the table, and a table that took it could undo a drag in progress.

## The first column stays inside the table

The first column does not scroll to the side. A saved width, a drag or a narrower window
could make it wider than the table: then its edge and each other column were off the
screen, and the user could not change that. Now a frame shows the first column inside the
table, with room for the other columns, and a drag of its edge stops there. The width of
the user stays: a wider window shows it again.

## A double click on an edge fits the column to its cells

After a double click on an edge, `egui_table` lays out the cells of that column on the
screen in a pass that sizes only, in a place of the narrowest width. The table takes the
widest title or cell of that pass as the width. The cells cut their text to their place, so
the column got the narrowest width and the state file kept it. In that pass, a title and a
cell now give their full width.

## The table owns the handle of each edge

The handle of `egui_table` took clicks and drags, so egui started its drag after a move of
6 points: until then the edge stayed. It also changed a width after its layout, one frame
late. Now the table puts a handle that takes only drags on each edge, above the titles and
rows. Before the layout, the width is the width at the press plus the move of the pointer.
A click changes nothing, and Escape gives back the width.

## A handle ends at the scroll bars of the rows

The handles went down to the bottom of the table, over the scroll bar below the rows. In a
table wider than its place, a drag of that scroll bar at an edge changed the width of the
column, and the table did not scroll. A handle now ends at the scroll bars of the rows.

## A click on the edge of a cut first column keeps its width

A narrow window shows less of the first column. A drag starts from the width on the screen,
so a click or Escape gave that cut width to the column, and the state file kept it. A move
to the right cannot make that column wider on the screen. Now a click, Escape and a move to
the right keep the width of the table.

## The first widths come from the table, not from the cells

A column has the width that its table gives until the user changes it. A width from the
cells of the first frame would depend on the cluster whose rows came first: the layout would
differ from run to run, and the state file could not tell a width of the user from a
measured one. A double click on an edge fits a column to its cells when the user wants it.

## A test of a drag moves as a mouse does

The first drag tests moved the pointer 6 points or more in each frame, at a scale of 1. A
mouse moves one point or less in a frame, on the pixel grid of a Retina display, and a
fast one moves far. The tests in `pods/mouse.rs` do each of these in a table of 1,750
points at a scale of 1 and of 2. They check the edge in the frame of each move.

## A kind is a trait of its object type

Each kind implements `Describe` for its type of `k8s-openapi`, in a file of its own. A
column is a function pointer from the object to a `Value`, so a view of each kind is one
generic table, and the compiler checks each field that a column reads. `Kind::visit` turns
the identity into the type. A const check in the list refuses a type that names an other
kind.

## A column has the text of kubectl, and a test compares it with the server

A user knows the columns of `kubectl get`, and the API server prints them in its table
form. A column that kubectl shows too has its text. The cluster test of the kinds reads
that table with each object for each kind, and compares the two for each cell. A copy of
those tables is the fixture of a unit test, so `cargo test` checks the columns too.

## A store of full objects starts on demand and stays 60 seconds

A tier B kind has a store of metadata for the search and the indexes. A table of it needs
the full objects, and a tier C kind has no store. Each such view holds a `Demand`; the
first holder starts the store, and the store stops 60 seconds after the last one. A view
that the user opens again soon then shows current rows with no new list.

## The manifest is a read of the server, not the copy of a store

A store removes `managedFields`, the copy of `kubectl apply` and the values of a Secret.
The manifest view needs the object as the server has it, so one GET through the gateway
reads it. A switch keeps `managedFields`, which most users never need. The YAML has the
keys in the sequence of the alphabet, as kubectl writes it.

## A cluster with no group of the API comes from the flag of k3s

The test of the state "not supported" needs a real server that does not serve a kind of
the app. k3s starts with `runtime-config` to turn off `autoscaling/v2`, as on a cluster
before Kubernetes 1.23. With `node.k8s.io` off, the API server never became ready: its own
informers read the RuntimeClasses.

## The view names its kinds, and the core holds their stores

A table of a tier B or C kind needs the full objects, and a view holds no handle to the core.
So the view sends `ShowKinds` with the kinds that it shows. The core holds a `Demand` of each
in each connected cluster, also in one that connects later, and the view reads the snapshots
in `ClusterData::objects`. The Pods need no command: each view has them.

## One task reads the manifest that the view asked for last

The detail panel shows one object, so a new request ends the read in progress. The task does
not end after a read: a job for each read would give a journal entry for each change of an
object. A read that fails shows in the panel with its reason. A request names the UID of the
object, and an answer with an other UID fails: a StatefulSet can make a new pod with the old
name during a read.

## A count of the sidebar that is not current has the mark of old rows

A store that is forbidden has no object, and a store in a pause keeps its old count. A plain
"0" or "25" would then look like the current count of each cluster (design rules 4 and 5). So
a count is plain only when each selected cluster has a live store with a complete list; any
other count has the open ring of the rows, and the page of the kind gives the reason.

## Each store asks for a repaint

The sidebar shows the count of objects of each kind, so each new snapshot of a store and each
new value of an index asks for a repaint. The notifier keeps the limit of 60 in one second.

## One page type for each kind, and the Pods keep their own model

The page of a kind (`views/objects`) has the follower of the stores, the notes, the bar, the
table and the detail panel. A kind gives a model: the Pods keep the model of milestone M1 with
the status of `kubectl get pods`; each other kind gets one generic model from the columns of its
description. So the weakness tests of each kind test one code, and a kind needs no view code.

## The worker computes the value of each column one time

A row of a kind keeps the value of each column, which the worker reads from the object. A sort
then compares values and reads no object, the text filter reads the texts of the row, and a
frame lays out the cells on the screen only. With 10,000 Deployments, the values cost memory
for each row; the frame time test holds the limit of 16 ms.

## A hidden sort column gives the sort back to the name

The arrow of the sort is in the title of its column. When the user hides that column, the
rows would keep a sequence that nothing on the screen tells. So the table sorts by the first
column again, which always shows.

## The shell holds the page of one kind

Each table has a worker thread and holds rows. The shell keeps the page of the open kind only:
a click on an other kind gives the rows of the old page to its worker and ends the thread. The
Connections page keeps the page and the store of the kind before it, so the way back is quick.

## The detail panel reads the conditions from the JSON of the status

Each kind has a condition type of its own. The panel writes the field `status` of its object
as JSON one time for each new version and reads `conditions`, so one section serves each kind.
The JSON of the whole object cost 9 ms in a frame for a ConfigMap of 70,000 keys, and 26 ms on
a CI runner. The section gives the status no color: `True` is good news for `Ready` and bad
news for `MemoryPressure`.

## A link of the panel opens the page of its kind and waits for the object there

A related object comes from an index as a kind and a name. The link opens the page of that kind
and waits until the store of the cluster has a complete list: then the panel opens, or a note
says that the cluster has no such object. A store of a tier B kind starts with the page.

## The sidebar is 196 points wide

The kinds have long names, such as HorizontalPodAutoscalers. At 148 points, half of them were
cut. The view tests run in a window that is 48 points wider than before, so the drags of the
column edges have the same places in the table.

## The quick search reads the stores of the app

The quick search sends no request: a worker thread reads the snapshot of each store of each
selected cluster. A tier B store holds the metadata, so a Secret is found by its name, labels
and owners, never by a value. A kind of tier C and a store that the server refuses are notes
with their reason, so no hit is never a proof of no object. 4 clusters with 60,000 objects
took 12 to 15 ms.

## The command table is in the core

The settings name a command and its key, and the app reports a bad name or a bad key with its
line and column. So the table, the shortcut type and the list of key names are in
`fresnel-core`, which has no GUI toolkit. Each key name is a name that egui reads, and a test of
`fresnel-ui` holds that rule.

## A shortcut needs Cmd, Ctrl or Alt

egui gives the text of a field as text events, and the key events of the same press come too.
A key with no modifier, or with Shift only, would act while the user types into a filter. So a
shortcut needs Cmd, Ctrl or Alt; a function key is the one exception. A shortcut with more
modifiers is read first, because Cmd+K of egui also takes Cmd+Shift+K.

## The settings file comes first, and only the settings view writes it

The core reads `config.toml` before the login shell, which can take seconds, so the keys of the
user act from the first frames. Only a save of the settings view writes the file. A parse error or
a newer version at the start leaves each setting at its default, with an error in the journal. An
unknown key is a warning, and the other keys stay in use.

## One namespace filter for each view

The namespace filter moved from the bar of the Pods table to the top bar, as plan section 11.1
has it, so each page shows the same namespaces. An object with no namespace passes each filter,
and the Nodes stay visible. The quick search ignores the filter. The menu lists the Namespaces
of the stores, the namespaces of the page and the namespaces of the filter.

## Back and Forward follow the object of the panel

Each object that the detail panel shows is a visit: by a click, a key, a menu, a link or a hit.
The same object again is no visit, and a visit after a step back drops the objects after it, as
in a browser. The history keeps 100 visits. When a filter hides the row of an object that a
link opened, a note offers to show it.

## The quick search holds snapshots only while it is open

A request to the worker of the quick search holds a snapshot of each store of each selected
cluster. The dialog empties the mailbox at its close, so a closed search holds no objects (plan
section 7.3). A new snapshot, a new state or a cluster that comes or goes gives a new request,
so a hit gets its mark when its store leaves the state live.

## A key view reads its one object while it is open

No store keeps a value of a Secret. The key view of a Secret or a ConfigMap reads its one object
with a GET, and the core reads it again when the metadata store, which is always on, shows a new
version. A watch of one object would need a second watch loop. The values live in the holder of
the view, a part of the connected cluster, so they go with the view and with the connections.

## A save of keys is a merge patch of the changed keys

The patch has each changed key and `metadata.resourceVersion`, never `stringData`. The server
leaves each other key as it is and refuses a save of an old read with HTTP 409. A change back to
the bytes of the read is no change. After a conflict, the view reads again, and the draft keeps
the changes of the user and names each key that both sides changed. The app does not send again.

## A value is text only when a text editor keeps each byte

A value is text when it is UTF-8 with no control character but tab, line feed and carriage
return. Each other value shows as its size and the type of its first bytes, because a text editor
would change bytes that the user does not see. A key of a ConfigMap stays in its map while its
value fits there; a value that is not UTF-8 goes to `binaryData`.

## A save in progress ends also when the view closes

The stop of a write in progress leaves its result unknown (design rule 6). So the holder of a key
view with a save that waits or runs stays until the save ends, and then drops its values. A
create of a Secret runs in one task of the core, one create after the other, for the same reason.

## The journal shows the end of a save that no view shows

A save can end after its view moved away, after a later save of the view, or when the
connections of its cluster close. No view shows that end, so the journal does, with the object
and no value (design rule 1). The same save again while it is on its way does not go: it would
come back as a conflict with the first one.

## The panel of a Secret hides each value until the user shows it

The panel reads the values when it opens, as Headlamp and Lens do, so Copy and the views of the
certificates and the registries work at once. A hidden value shows dots and has no editor. The
diff before a save hides the values too, and its summary still tells a change of the line feed at
the end. The values live in the panel and in the dialog, and go when they close.

## A draft moves onto each new read, and a save waits for each conflict

A new version can come while the user edits. A draft with no change takes its place. A draft
with changes moves onto it: a change that the server has now goes, and a key that both sides
changed shows both values. The save waits for a choice for each one, so it never writes over a
change that the user did not see, and it goes with the version of the new read.

## The save of keys asks with the diff of each key, and its bar is above the keys

The dialog names the cluster, namespace, kind, name and version (plan section 11.2) and shows
the lines that each changed key loses and gets. It holds its save, so the save that goes is the
one that the user saw. The bar with Save and the state of the last save is above the keys: a
long list of keys would hide it below the dock.

## The keys pass the gate of the panel and wait for a save

A change of the keys is the action "Edit keys" of the panel, so its gate decides it: the rules,
an access review when they cannot tell, and an object that left its store. The dialog of a save
reads that gate in each frame. While a save is on its way, the keys and Discard wait: an edit
then would meet the answer of the save as a change of the server, a conflict with the own save.

## A create of a Secret is pending from its click

The core takes a command a moment after the click, and later while it connects a cluster. A
second click in that time would send the create again, and the server would refuse it as
"already exists" for the Secret of the first one. So the dialog shows the create as pending
until the view has a newer job. Two rows with one key name stop the create: the Secret would
keep one value with no word of the server.

## New Secret is a command of the command table

Cmd+Shift+N, the quick search and a button of the Secrets page open one dialog over each page.
The cluster and the namespace are fields of the dialog, with the first connected cluster and the
one namespace of the filter as defaults, so a Secret goes to a cluster that the user sees. The
dialog shows the state of its create, and "Open it" opens the new Secret.

## Each operation is a job in a task of its own

An order runs in a task that runs one time, so a rollout status that waits does not hold the
other jobs, and each row of a bulk action gets its own state. The list keeps 500 jobs and counts
the ones that leave. A job whose task stops before its end gets the state "result not known" when
it can have sent a write, and "failed" when it only reads.

## A JSON patch goes as the request of a merge patch with its own content type

kube builds a JSON patch only with the `jsonpatch` feature and one more crate. The rollback of a
Deployment is the one JSON patch of the app, and its body is JSON already, so the request of a
merge patch with the content type `application/json-patch+json` is the same request.

## History and rollback work on the JSON of the server

A rollback copies a pod template back into a workload. A type of `k8s-openapi` drops each field
that it does not know, so a field of a newer server would leave the pods. The procedure reads the
workload and its ReplicaSets or ControllerRevisions as JSON and compares templates as JSON.

## Run again checks the new Job before it deletes the old one

The server checks the new manifest in a dry run with a name that it makes, because the old Job
holds the name. The store of the Jobs must follow them, and the manifest must have its text. Then
come the delete, a wait for its watch event and the create. After the delete, the outcome holds
the manifest for a copy. A Job whose labels copy its template gets none, so the server copies
the new ones.

## The rules of a namespace decide an action, and HTTP 403 drops them

One SelfSubjectRulesReview for each namespace that a view opens gives the rules, which stay 5
minutes. An action on the cluster and rules that are not complete are unknown: an access review
asks the server. A review with no status is a failure, not a denial. The rules are a hint, so a
job that the server refuses with HTTP 403 drops the rules of its namespace, and its state shows
the message of the server.

## The core keeps 256 answers of the permissions of each type

Each frame copies the permissions of each cluster, and a view can ask about each object that it
shows. Thus a cluster keeps the rules of 256 namespaces and 256 answers of access reviews. The
oldest answer leaves first, and a view that needs it asks again, so nothing is lost. A review on
its way stays: the queue of 64 reviews limits those.

## The same order does not run two times at once

A fast second click gives an order again while its job runs. A second "roll back to the revision
before" would undo the first one, and a second "run again" would race the first one for the name
of the Job. Thus that order ends at once as not sent, with the number of the job that runs.

## An action passes a gate before it runs

The header, the menus, the keys and the quick search ask `views/act` for each action. Its gate
closes it for a state that kubectl refuses (a restart or a rollback of a paused Deployment, a
second suspend) and for a denial of the rules, each time with the reason.
A permission that the app does not know leaves the action on: the rules are a hint, the server
decides, and the core handles HTTP 403.

## A view asks for a permission one time until the core has it

A frame decides each action that it shows, so a question in each frame would fill the queue of
the core. The panel, the menus and the dialog each keep what they asked. A question goes again
when the core has no entry any more, for example after HTTP 403 dropped the rules, and a failed
read goes again one time for each new panel, not in a loop.

## The confirm dialog lists each target and decides it in each frame

The dialog names the cluster with its color, the namespace, the kind and the name of each
target, and tells the warnings of research 08. In each frame it reads each target from its
store and the rules: a target that goes away, that a new object of its name replaces, or that
the rules forbid shows its reason, and the button is off. So is a count of targets over the
free places of the job list.

## The bulk actions are a menu of the selection

A bar of its own for the selected rows would move the rows down when a click with Cmd selects
the second row, and the next click would hit an other row. The bar of the table has no room for
three buttons next to the filters while the panel is open. So the count "2 selected" is a menu
with scale, restart and delete, each one off when the rules forbid it for one of the rows.

## The revisions of the panel are the last job that read them

A ControllerRevision has no data in its store, and the ReplicaSets are full objects only on
their page. So the panel shows the outcome of the last "revision history" job of the object that
went out, with a rollback to each revision. A newer job that the core did not send, such as a
second click while a read runs, is a note. The Operations tab shows the same jobs, so the two
never disagree.

## "Copy kubectl command" lists each command of the object

One key copied only `get`. The dialog lists get, edit, the logs and the exec of each container,
and a port forward of each port, each with the context of its cluster. A remote port below 1024
gets the local port 8000 more, because a lower port needs root on the Mac.

## The page of the CronJobs holds the Jobs too

The panel of a CronJob shows the state of each of its Jobs. The Jobs are a kind of tier A, so
their store runs already; `ShowKinds` with both kinds gives the view their snapshot, and no
request goes. A job that the user starts opens the Operations tab, so each click has an answer.

## Own types and readers for the metrics API

`k8s-openapi` has no types of `metrics.k8s.io`. `k8s-metrics` 0.28 fails a whole list when one
container has no memory value, and `kube_quantity` 0.9 reads `5E` and `1Ei` wrong. So the core
has own types that accept a missing field, and own readers of a quantity and of a Go duration,
each with unit tests. An item that does not fit is a count with its reason, not a failed list.

## The history of the metrics stays in memory, with a limit for each cluster

The sampler keeps one hour of samples and 24 hours of minutes in memory. A limit for each
cluster, not one for all, keeps a large cluster from pushing the history of a small one out.
The limit counts the chunks of 64 samples of each tier: a soak measured that a short series
holds a full chunk. A history from before the start of the app needs Prometheus.

## A cluster with no metrics API gets a poll each 5 minutes

A 404 of both metrics lists means no metrics-server, which a user installs seldom; two reads each
15 s would give the same 404 again. The next poll then comes after 5 minutes, and "retry now", a
wake and a network change end that pause. After a 503, the sampler reads the APIService of the
metrics one time: its `Available` condition tells why the API server cannot reach metrics-server.

## The CPU and memory columns come after the age

The columns of the Pods fit next to the sidebar in a window of 1,328 points; the two columns with
a bar take 230 more. After the age, each other column keeps its place, and the column choice can
hide them. A table sorts by the values of one poll, so its rows hold them: each poll of a cluster
gives the table new rows, as a change of a store does.

## A chart shows a fixed range up to now, with no zoom

The range moves with the clock in each frame, so a zoom or a drag would hold for one frame only;
the choice of 5 minutes to 24 hours is the zoom. The charts of a panel share their time axis and
their cursor, and their value axes have one width, so their times line up.

## A line has a gap after 2.5 expected distances

A poll each 15 s can get the same scrape of metrics-server again, and the next poll then misses
one sample: a distance of two periods is no fault. A line stops where two samples are more than
2.5 distances of their tier apart: the period in the fine tier, one step in the coarse tier.

## A log stream asks for the times and reads raw bytes

Each stream asks for `timestamps=true`: the merge of many pods sorts by the time, and a new
stream starts from it. The view hides the time when the user wants. The stream gives bytes,
which become lines of 64 KiB at most, because a program can write with no line end; a reader of
lines would end the stream at the first byte that is not UTF-8.

## Escape codes become styles at ingest, with vte

The parser of `vte`, which the terminal of M10 needs too, gives each SGR code as a style. The
text of a line keeps no escape sequence, so a search reads plain text and a color code in a word
does not hide it. A style holds into the next line of the same source, as in a terminal. A
synchronized update would hold its bytes, so it ends with its line.

## A new stream starts at the full second of its latest line

kube rounds `sinceTime` to the nearest second, and the kubelet drops each older line: the time of
the latest line could lose half a second. The new stream thus sends the lines of that second
again. The view drops a line while its time is one of that second, as often as the view has it;
the first other line ends the drop. Each gap gets one marker line. On k3s, a reset of each
connection lost no line.

## A step back of the clock of a node starts the latest second again

The kubelet drops each line before `sinceTime`. A line more than a minute before the latest
second of its source tells that the clock of the node went back, and a new stream from that
second would lose each line until the clock reaches it again. The latest second thus starts again
at that line: the next stream shows some lines two times and loses none.

## A source waits for a change of its own pod

After a refusal, or while its container does not run, a source waits for its pause or for a change
of its pod in the store. The store of a busy cluster changes each 30 ms, and a wait for any change
would send a request at each one, with no pause.

## The pod tells what the end of a stream means

A stream ends when its container ends and when its connection closes. The source reads the pod in
its store: the instance that the kubelet serves by its own rule, and the restart policy. A new
instance gets a marker and a stream, an instance that still runs a new stream after a pause, and
a container with no log a wait with its reason and no request. A container that does not start
again ends its source.

## A stream with only a text of the kubelet is a refusal

On k3s, the status of a pod in a loop of crashes names for some seconds an instance that the
runtime removed. The kubelet then answers with HTTP 200 and "unable to retrieve container logs",
with no time. A stream with only lines with no time is thus a refusal: the source waits for a
change of the pod with that text as its reason. A line with no time between real lines is a
marker.

## The lines of many pods merge by their times with a hold of 250 ms

A line goes into the view when each open source has a line, after a wait of 250 ms, or when the
waiting lines hold an eighth of the bytes of the ring. A slow source holds the view 250 ms at
most, and a fast one cannot fill the memory. A later line of the slow one goes to the end with
the mark "late": each number of a line stays for a scroll position and a selection.

## The ring of a view is a vector of imbl

A view gets the lines of a moment as a copy of a pointer, and a push changes few nodes, so the
core publishes the view each 30 ms and the UI holds no lock. The ring keeps 200,000 lines and
128 MiB, and it counts the lines that left. On k3s, 1,000,000 lines of eight pods added 27 MB to
the heap at most.

## A view has 50 streams, and its default container is the one that restarts

kubectl follows 5 pods of a selector; a workload of the app can have more, and each stream is one
stream of the log channel. A container over the limit is a count in the view, and a stream that
ends frees its place. Without a choice of the user, the view reads the container that restarts
most in its pods, else the one of kubectl.

## A view that starts again after a panic has no line, and a count tells it

The sources of a view stop with the run of its task, so a new run cannot continue their lines.
It starts with an empty ring and new sources, and `LogView::restarts` counts such runs, so the
view can tell that the earlier lines are gone. A source keeps its lines after a panic of its own
task: it starts from its latest line with a marker.

## The log sessions belong to their connected cluster

`ShowLogs` names each view that the UI shows. The cluster of each view runs its session, keeps it
while the view stays, and stops it with the view or with its connections. The same request keeps
its lines; a change of the options is a new request with a new session.

## The test of a million lines counts the heap with eight pods

The test binary counts each allocation. The kubelet rotates a log above 10 MiB, and a stream that
follows can stop at a rotation, so eight pods write 125,000 lines each, some 6 MB each.

## An HTTP 429 with no Retry-After refuses one request and throttles nothing

The API server sets `Retry-After` on each throttle. An eviction that a PodDisruptionBudget blocks
gets HTTP 429 with no header and a cause that names the budget. As a throttle it went out four
times and held each request of its cluster for a second. Now the drain gets it at once, shows the
budget by its name and sends the eviction again after 5 s, as kubectl does.

## A drain follows kubectl drain, and a pod that blocks stops it before an eviction

The job cordons the node, lists its pods, reads their DaemonSets and gives each pod the verdict of
the filters of kubectl. A pod that blocks fails the job; the dialog shows the same verdicts first
and keeps its button off. A cancel or the time limit stops the drain, and the node stays cordoned
after each end, as kubectl leaves it: the Operations tab says so, and the user uncordons it.

## Each pod of a drain has its own task, and the pod store tells its end

As kubectl, the job has a task for each pod, in a `JoinSet`: a pod that a budget holds waits
with no effect on the others, and a panic fails that pod only. The wait for its end reads the pod
store. The eviction keeps the UID of the listed pod, so a new pod of its name answers HTTP 409:
the pod is gone when the store does not show it, else the conflict is a refusal for now.

## A drain evicts no pod when its list has a pod of an other node

The server selects the pods of the node by a field selector. A server or a proxy that drops it
gives each pod of the cluster, and the drain would evict them all, so the job checks the node of
each pod first. After the cordon, no end of a drain is "not sent". A pod whose eviction the server
took stays "terminating" after a cancel: it goes by itself.

## The log pane has its own rows and its own scroll position

The scroll area of egui needs the height of each row and adds them in an `f32`, which is not
exact past some 400,000 rows, and its label selection knows only the rows on the screen. The
pane keeps a line and a row of it as its position, lays out the rows on the screen only, and has
its own selection by line and byte. A frame with 200,000 lines took 1 ms or less.

## A row of the pane is a node of the accessibility tree

The pane paints its text itself, so a screen reader would read nothing there. Each row on the
screen gets a node with the role of a list item and the text of the row, with its place: egui
gives a place only to a widget that takes the focus. The view tests read the rows in that way.

## A save of a log goes to the folder of downloads, with no dialog

A dialog of the system needs one more crate and a window, which no test can drive. The core
writes each save into `~/Downloads` as a new file with the cluster, the object, the part and the
time in its name, and never over a file that exists. The tab shows the path, the size and a
cancel, which removes the part that was written.

## A download is a job that writes a new file, and a Secret asks first

The Download action of plan section 10 reads the manifest from the server, as the Manifest tab
does, with no `managedFields`, and writes it as a new YAML file in the folder of downloads with no
dialog, as a log save does. It is a job, so the Operations tab shows its file or its error. The
file of a Secret has the value of each key in base64, so that download asks first and tells it.

## A save that does not end removes its file

A part of a log would look like a full one. A cancel, a failed write, a panic and a stop of the
cluster or of the app remove the file of a save; the drop of its task does the last two. A save
holds a stream, so four saves of a cluster write at a time, and a fifth one fails at once. Each
part of a file name has a limit: the name fits in 255 bytes.

## The search of a log ignores the case until the text has a capital letter

One field and no switch: a text in small letters ignores the case of ASCII letters, and a text
with a capital letter keeps it, as `less` and ripgrep do. The search and the filter read the text
with no escape sequence on the worker thread of the tab, in parts of 20,000 lines, so the count
grows while a frame stays short.

## The dock with a log view has a height of its own

A log needs rows, and the tab has a bar of two rows and the state of each source. The dock with a
log tab is a second panel with its own default height of 380 points, which keeps the height that
the user gives it. The other tabs keep the dock of 170 points.

## The overviews count on a worker thread, in the namespace filter of the tables

A count reads each object of a kind: four clusters with 10,000 pods each would hold a frame. The
page gives the snapshots of each cluster to a worker and draws its last counts; the state of each
store comes from the frame, so a count of a store that is not live has its mark. The counts follow
the namespace filter, so a link to a table with the problems filter shows the rows of its count.

## The version of a cluster is the version of its API server

The Cluster overview shows `gitVersion` of `GET /version`, as `kubectl version` gives the server,
not the version of each kubelet. A task reads it after the connect and each 10 minutes, so an
upgrade shows. A failed read keeps the version of before with its reason, and a read follows 15 s
later. The answer needs only `gitVersion`, so a proxy that drops the other fields changes nothing.

## The CPU of a cluster counts against the allocatable part of its nodes

The overview shows the sum of the NodeMetrics of a cluster against the sum of the allocatable part
of its nodes, with the requests on them at the last poll as the mark of the bar, as the row of a
node does. A node with no allocatable value leaves the sum out: a sum of some nodes would give a
false part. A node with no sample shows in the words: "sum of 2 of 3 nodes".

## One table gives each setting its key, default and bounds

`config::table` lists each setting of the fixed groups with its group, key, label, default and
bounds, as the command table lists the commands. The reader of the file, the step that gives the
values to the core and the settings view read it, so a setting has one name and one range. A test
holds each default equal to the default of the code.

## A number outside its bounds takes the nearest bound, and a period of 0 is refused

A value outside the bounds of its setting takes the nearest bound, with a note at its line and
column in the journal. A period or a time limit of 0 is refused, and the default stays: a period
of 0 would run its loop with no pause, and a limit of 0 would fail each request. The settings view
and the core refuse each such number before a save, so the file has the number that the app uses.

## The connection settings act at the next start

The network, credential plugin, metrics, log and Events settings act at the next start of the
app. The core builds the connections, stores, sampler and log views of a cluster with them, and a
change under a running connection would need a second path in each of them. The journal tells
when a change of the file waits for a start. The other settings act at once.

## A look at the files each 2 s, with no file system events

The core takes the size and the time of change of the settings file and of each kubeconfig file
each 2 s. An editor that saves a new file under the old name, a symbolic link and a folder that
comes later each need a case of their own with the events of macOS; a look has none. The stamps
come before each read, so a change during a read gives one more read.

## A settings file that does not parse keeps the settings of the last read

After a change, a file that does not parse or has an other version leaves the settings of the last
good read in use, with an error at its place. A mistake in an editor must not make a read-only
cluster writable or remove the keys of the user. At the start, such a file gives the defaults.

## The settings view writes a change with toml_edit, and never over a file it cannot read

A save sets or removes the keys of the changes and keeps each other byte: comments, blank lines
and the sequence of the keys. The core refuses a save to a file with a parse error or an other
version, and a new text with a problem that the old text has not. A new text goes to a second
file, which takes the name of the file in one step; a symbolic link stays, and its file changes.

## A read-only cluster is closed in the view and refused in the core

Each action with a confirm of the command table, a key save and a new Secret are changes. A view
closes them with the reason, and the core refuses them too: a job, a save or a create ends as not
sent, and the server gets no request. A read, such as the rollout status, runs. The confirm rule
`type-name` keeps the button of each of these changes off until the name of the cluster is typed.

## Each command that runs has a key, and a change needs Option or Shift

The command table gives each command that the app runs a default key; an action of a later
milestone gets one with its milestone. A change of a cluster uses Option or Shift, so Cmd+C,
Cmd+Backspace and the other keys of a text field start no dialog. `?` opens the list of the keys,
and a key that a text field takes as text acts only when no text field has the focus.

## The areas take the focus of egui

Cmd+1 to Cmd+4 and F6 put the focus of egui on the open entry of the sidebar, the table, the
selected tab of the panel or of the dock. egui then moves the focus with the arrows and acts on
Space and Enter, and each focused button has the active look. The app needs no focus model of its
own; the table keeps its own keys for its rows.

## The core decides a notice, and the window tells when it is hidden

A task of the core looks each second at the jobs and the selected clusters. A failed job gives one
notice; macOS shows no banner over the window of the focus, so this needs no check of the window.
A lost cluster gives one notice for each loss when it stays lost for the time of the settings while
the window is minimized or has no focus. The program shows notices only from its bundle.

## The alias of a cluster shows in the bars, and the tables keep the context

An alias of the settings replaces the name of a cluster in the top bar and the status bar, where
room is short. The tables, the panel, the dialogs and the journal keep the name of the context: it
is the identity of the cluster, and a dialog of a change must name the target as kubectl does.
## The soak compares each store with a list on a path of its own

A store and a list are seldom equal while the cluster changes, so the soak tests "at least as
new": each listed object is in the store in its version or later, each other object came after
the list, and a second list decides an object that one side lacks or has with an other UID, as
after a recreate. The lists skip the fault proxy. A store that shows "live" and is behind for over
20 s fails.

## A soak check ends at its limit, and a store or a log view must recover

A check of a store that shows "live" past 20 s ends at once, so a gap near the end of the soak is
in the report. A store that is behind for 5 minutes with a visible state did not recover: the
longest break of the harness is 3 minutes. The pods of the log view write two lines each second,
so 5 minutes with no line is a view that stopped; no line at all fails too.

## The soak counts the heap with its allocator

The memory of the soak is the count of the bytes that the allocator of `fresnel-cli` holds, not
the resident size: a growth shows at once and the same in each run. The records of the soak
itself are copies with no free room, which the soak measures with the free room of their list:
they are no part of the heap that it judges, also after a day.

## The soak judges the floor of the heap with no buffer

The buffers of the app have limits: 64 MiB of metrics, 128 MiB of log lines, 10,000 journal
entries, 20,000 Events. A growth limit cannot tell a leak from a buffer that fills. The soak gives
each buffer a small limit and checks it each minute. The heap with no buffer, its lowest value in
5 minutes, may rise by 4 MiB at most after the warm-up: in six runs it rose by 0.8 MiB at most.

## A log line that the soak could not read fails it

The ring of the log view is small in the soak. After a line that left it before a read, which can
be of each source, no number counts as lost. The ring holds the lines of the longest break of the
harness, so such a line out of an outage of the environment fails the soak: it could hide a lost
line.

## Each minute of the soak has a memory account of the core

`Core::memory` gives the items and the bytes of each bounded part: each store, index, log ring
and metrics history, the journal, the tasks, the jobs, the forwards and the channels. For a store,
a ring and a history, the measure is the bytes that a copy allocates on the thread of the walk,
which the allocator counts for each thread. A part above the limit of its buffer fails the soak;
the report names the parts that grew.

## The harness of the soak is a program of the test kit

`xtask` uses no other crate of the workspace, so its build stays small. `cargo xtask soak` builds
`fresnel-cli` and `fresnel-soak`, a program of the test kit with k3s, the fault proxy, the changes
and the faults, and runs it. The core runs in a child process of the harness, so the heap and the
connections that the soak records are those of the core alone.

## An outage of k3s is no failure of the app

In a 24-hour soak, the API server of k3s panicked in a restart and stayed down for 38 minutes.
The harness looks at it between the faults; after 150 s with no answer, it restarts the
container, then recreates the cluster, and writes the outage into the file of the faults. Checks
and log lines that cannot come then count apart; a gap with no visible state still fails. A
jump of the wall clock is a sleep.

## A fast soak puts the changes of hours into one hour

`--fast` gives four times the changes and the faults, ten times the log lines, and a recreate of
the cluster in the middle of the run: each object gets a new UID, and the resource versions start
again, as after a restore of a backup. A part of the core that a UID, a pod or a connection keys
and keeps shows in a short run. Restarts of k3s keep their pace: each start loads the machine.

## Each difference of the systems is in a platform module

`fresnel-net`, `fresnel-testkit` and `fresnel` each have a `platform` module with a variant for
macOS or unix and one for Windows, with the same names. One place shows what differs, and a
build for one system checks that its variant has each name that the code uses. A test that needs
one system says so with a `cfg`.

## Windows runs no login shell

On macOS a program from Finder has a short `PATH`, and the login shell gives the rest. On
Windows, Explorer gives each program the variables of the user and of the system from the
registry, so the environment of the process is complete. The app uses it as it is
(`EnvSource::Process`), the list of fixed folders after `PATH` is empty there, and the settings
view has no row for the time limit of the login shell.

## A child on Windows starts suspended in a job object

Windows has no process group. A job object holds the child and each process that it starts, one
call ends them all, and the close of its last handle ends them too, also at a crash. The child
starts suspended, so it starts nothing before it is in the job. After a normal exit the job no
longer ends its processes, so a helper of the plugin stays, as on unix.

## A bare plugin name on Windows tries the extensions of PATHEXT

kubectl finds the plugin with the search of Go: a name with an extension as it is, then the name
with each extension of `PATHEXT`. The app does the same, so `command: doctl` of a kubeconfig finds
`doctl.exe`. A variable name has no case on Windows, so `Path` and `PATH` are one variable.

## The folders on Windows come from APPDATA and LOCALAPPDATA

The settings are in `%APPDATA%\fresnel`, which moves with a roaming profile, and the logs in
`%LOCALAPPDATA%\fresnel\logs`. The app reads the variables of its environment and not the API of
the known folders, which the `directories` crate uses: a test then gives its own folders, as it
gives `HOME` on macOS. The home folder is `USERPROFILE`, with `.kube\config` and `Downloads`.

## The lock on Windows holds one byte after the end of its file

A lock of Windows stops each read of its bytes through an other handle. A lock of the whole
file, as on macOS, would hide the process id from the second process, so its message would not
name the process that runs. The lock holds the byte at 2 to the power 62 of the file.

## A notification of Windows is a balloon of an icon in the notification area

A toast of the toast API needs an app identity (AppUserModelID) from a shortcut in the Start menu
or a key of the registry, and the app has no installer. A balloon of `Shell_NotifyIconW` needs
only a window of the app, and Windows 10 and 11 show it as a toast with the name of the program.
The icon comes with the first notice and goes at the quit. The activity against App Nap does
nothing on Windows.

## Windows tells the time asleep for the wake detector

The monotonic clock of macOS and of Linux stops during a sleep, so the wall clock jumps against
it. The monotonic clock of Windows, `QueryPerformanceCounter`, counts a sleep, and no jump shows.
The interrupt time of Windows counts a sleep too and its unbiased variant does not, so their
difference is the time asleep. The detector takes the larger of the two signs, so one sleep
counts one time on each system.

## The network change detector of Windows reads the routes only

The interfaces of Windows come from a call with a buffer of linked records, for each look. The
source addresses of the default routes change with a new network, a cable or a VPN, and the
keepalive ping finds each connection that a change broke, so the detector of Windows reads
only the routes.

## A checkout has LF line ends on each system

Git for Windows changes LF to CRLF by default. The tests compare texts and fixtures byte for
byte, so `.gitattributes` keeps LF in each checkout.

## The tests of the shell scripts run on unix

The fake plugin and the fake login shell of the tests are shell scripts, and Windows has no
shell for them. Their tests, and the tests of a FIFO, of mode bits and of the macOS bundle,
have `cfg(unix)`. The job object has its own tests with `cmd.exe` and `ping.exe`, and each other
test runs on Windows in CI.

## A start error on Windows shows in a dialog

A release build for Windows has no console, so the text on stderr of an error before the window,
such as "fresnel runs already", shows nowhere: a message box of the system shows it. A second
start first brings the window of the process of the lock file to the front, which Windows allows
a process that the user just started. Finder starts no second process of an app that runs.

## Each commit of master that passes CI makes a release

When `ci` of a push to `master` passes, the workflow `release` builds the app for macOS arm64 and
the program for Windows x64 of that commit, so a commit with a failed test never becomes the
latest release. It checks each zip file and makes the release, with the commits since the one
before; the 20 newest stay. A newer run cancels older builds; the job that publishes has its own
group, so a release that has begun ends.

## Only a run on master publishes a release

A manual run of `release` on an other branch, as the test of a workflow change on a `ci/*`
branch, builds and checks the zip files and makes no release. Its release would be the newest:
`gh release download` would get it as "Latest", and it would push a release of master out of
the 20 that stay. A release that is not "Latest" would still take one of the 20 places.

## Only the head of master publishes a release

Run 38985614286 failed at `gh release create` with HTTP 403: a push changed `.github/workflows`
after its ci, and a tag on an older commit whose workflow files differ from master needs the
permission workflows. An older build could also become "Latest" after a newer one. The job
`publish` reads the head of master with gh and its token, in a public or private repository, with
no token in git; an older commit ends with a notice: the newer one releases.

## A push between the check of the head and the release is a known race

A push can come after the job that publishes read the head of master and before `gh release
create`. That release of the older commit is then "Latest" for the minutes until the release of
the newer one, and its tag can fail with HTTP 403 when the workflow files differ. A second check
before the create makes the time shorter, not zero; GitHub has no lock for it, and a push to
master is rare, so the race stays.

## The version of a release has the run number of its workflow

A release is `0.1.0+build.N`: the workspace version and the run number of the workflow, which grows
with each run. Its tag is `v0.1.0-build.N`, as a `+` needs an escape in a URL. `cargo xtask` makes
the version from `FRESNEL_BUILD` and gives its text to the program, which prints it at `--version`,
to `Info.plist` and to the resource of Windows. One rule thus makes each form, and the workflow
checks the text of each program.

## The program for Windows gets its icon and version from a resource file of xtask

Explorer and Task Manager show the icon, the name and the version of a program from its resources.
`cargo xtask windows` writes the resource file, with the icon of the app as PNG images, and gives it
to the linker of the program alone. A resource compiler, a build script or a crate for this would
add a tool of the Windows SDK or a dependency to the build.

## A release has no signature of Apple or of Microsoft

A signature of Apple needs a paid developer account and a notarization of each release, and one of
Microsoft a certificate. The bundle keeps its ad hoc signature, so macOS stops the first start after
a download in a browser, and SmartScreen of Windows asks at the first start. The README tells the
way past each.

## A release carries the license texts of its crates

The MIT and Apache licenses of the crates and the OFL of JetBrains Mono ask that their notices go
with a binary. Both zip files carry `THIRD-PARTY-LICENSES` of `cargo xtask notices`: each crate, its
license and the texts of its package, each text one time. `cargo tree` of each target gives the
crates: `cargo metadata` unifies the features of the workspace and named 22 crates that no build of
the program has, one tree of both targets 2 of them.

## The pictures of the README come from the view tests

`cargo xtask screenshots` draws eleven pictures in view tests, on made-up clusters with one
fixed time: a run needs no cluster, and two give the same bytes. It needs macOS: the terminal
takes its bold face from the system. A picture leaves out the margin of the harness: the window
has none, and each pixel is opaque. oxipng compresses each with no loss below 450 KB at scale
1.5. They add 19 lines to the README.

## The legend of a chart is beside its heading

The legend of `egui_plot` lies over the plot: with a line for each pod, it hid the newest
samples, and the lines ran through its names. The legend is now a row beside the heading of the
chart, with a dash for each fixed line. Each entry acts as before: a click hides its line, which
leaves the bounds of the value axis and the tooltip, an Alt+click shows it alone, and the pointer
draws it thicker.

## A pod of an owner shows by the rest of its name

The legend of a chart and the gutter of a log view name the pods of one owner without the start
that all their names share, up to a dash: `gn8jp`, `7d9c5b8f6-gn8jp` in a rollout, `0-x7k2p` in
an Indexed Job. The view names the owner. A pod of a StatefulSet keeps its full name: a number
alone reads as a value. A gutter name that is too long shows its end, where the names differ.

## The log gutter of the pods of an object holds a rollout name

The gutter of a log view is as wide as its widest name, and for the pods of an object at least
16 characters: a rollout name, `7d9c5b8f6-gn8jp`, has a ReplicaSet hash of up to 10, a dash and
an end of 5. Before, the first pod of a new ReplicaSet grew the gutter from 6 to 17 columns,
which moved the text under a user who read an earlier line. A Pod view, of containers, has
no minimum.

## CI keeps the build of the dependencies, and only master saves it

Each job caches its build of the dependencies with `Swatinem/rust-cache`. A new `Cargo.lock`
restores the newest entry of the job, and before a save the action removes the workspace crates
and those that left the lock, so an entry stays small. Before, a new lock missed, and a job that
timed out saved nothing for the next run. A branch or a pull request restores the entries of
master and saves none: the repository has 10 GB of cache.

## A pull request to master runs ci and makes no release

An outside contribution comes from a fork, so `ci` also runs on each pull request to `master`,
with a token that only reads. The event is in its concurrency group: a run of a pull request
never cancels a run of a push to `master`. `release` builds only after a run of a push. A pull
request from the branch master of a fork passes its filter `branches`, but the builds skip it,
and their group differs.

## The manifest editor is a widget with its own rows

The text widget of egui lays out its full text in each frame and builds a node of the
accessibility tree for each row. With 8,000 lines, a frame took 8 to 11 ms with no input and up
to 47 ms after a key press. The editor has its own rows: a frame lays out the lines on the
screen, and egui keeps the galley of a line that did not change. A key press takes 2.3 ms.

## The undo of the editor keeps changes, not copies of the text

The undo of the text widget of egui keeps a copy of the full text for each step: 100 steps of a
manifest of 300 KB are 30 MB. A step of the editor keeps the text of its change, and characters
typed in one place with less than a second between them are one step. The history keeps 1,000
steps and 16 MiB at most.

## A binary value of a Secret in the editor has the tag !!binary

The editor shows each value of a Secret that is text, by the rule of the key view, decoded. A
value that a text editor cannot hold stays base64 with the YAML tag `!!binary`, which
serde-saphyr writes for bytes. The parser reads a tagged value as its base64, so a save can send
it as it is and encode the others. `stringData` would keep a key that the user removed.

## The check of an edited text runs on a worker, and a hint refuses nothing

serde-saphyr parses each change with the scalar rules of kubectl and gives the line and column of
an error. The events of its parser give hints: a value that reads as a boolean or a number, a
plain key that kubectl changes, an other kind, name or namespace, a bad `!!binary` value. Only
the parser and the server refuse a text. A parse of 8,000 lines takes some milliseconds, so it
runs on a worker thread.

## The editor reads its object with a request of its own

An editor needs one read of its object, also while the panel shows an other object, and the
read of the Manifest tab ends for each new object. One task of the core reads the object of each
new editor, all at the same time, so a cluster that does not answer holds no other editor. The
text then belongs to the editor; a closed editor drops its read.

## An editor keeps the keys that are text, and Cmd+F finds in it

The shell runs the command of a key before the widgets. While an editor has the focus, a key
that is text, such as `?`, goes into the text, as in a text field, and Cmd+F opens the search of
the editor in place of the filter of the table. Edit manifest has the key Cmd+Shift+Y, for YAML:
Cmd+Shift+E edits keys. Its gate closes it in a read-only cluster.

## A text of more than 8,000 lines is read-only, and a long line shows a part

Plan section 12.9 sets the limit. A larger manifest opens read-only in the same widget, with its
colors, search and copy, and a paste that would pass the limit does not go in. A value of
megabytes on one line would cost seconds for its galley, so a line of more than 2,000 bytes lays
out the columns around the screen, and the lexer reads its first 4 KB.

## An edited text has 8 MiB at most

A paste of a line of megabytes, such as a minified file, passes the line limit, and each key
press copies the full text and checks it on the worker. A change that would make a text larger
than 8 MiB does not go in, and a larger text can get smaller. The API server takes a request of
3 MiB at most, so a larger text has no save.

## The core reads 8 editors at most

Each editor holds a text of up to 8 MiB, and its save view up to three copies. The view opens 8
editors at most, and the core has the same limit (`EDITOR_LIMIT`, design rule 12): of a longer
list it reads the first 8, and the journal tells of the others, so no view can make the core
hold texts without a bound.

## A save of an editor is a dry run, a diff and a replace with the version of the read

Plan section 12.9 asks for a dry run and a replace. The dry run gives the object as the server
would store it, so the diff before the save shows what changes, and the dialog holds that
text: the save that goes is the one that the user saw. The replace names the version of the
read in place of the one in the text, so a save never writes over a change that the user did
not see.

## A save checks each field strictly, as kubectl edit does

With `fieldValidation=Strict`, the server refuses a field that it does not know or that the text
has two times, where it would drop it with no word. The refusal comes in the dry run, with the
words of the server, and the text stays. The parser refuses only YAML that it cannot read, and
a hint refuses nothing, so a value such as `0700` goes as kubectl reads it: as the number 448.

## A conflict merges the lines of the two edits

After HTTP 409 the save reads the object again and merges the text of the user and the new
text of the server on the text of the read, line by line, as diff3 does: the texts have one
form, so a line is a field. Changes of the same lines are a conflict with three versions, and
so is a change that touches an insertion of the other side. The merge goes into the editor
for a new save.

## The line diff is Myers' algorithm with a limit of 1,000 changed lines

The app has no diff crate. Myers' algorithm gives the fewest changed lines, after the lines
that the texts share at the start and at the end. Its time and memory grow with the square of
the count of changes, so past 1,000 the lines from the first to the last change are one change:
the diff then shows a new text, and a merge with such a text is a conflict.

## The diff of a large save dialog runs on a worker

Within its limit of 1,000 changes, Myers' diff of 7,000 equal lines of 400 characters took 38
ms in a frame of a release build, and 1,000 lines of 6,000 characters that differ at their end
41 ms: each compare reads two lines to their first difference. The diff of texts of more than
1,000 lines or 128 KiB in all runs on a worker, and Save stays off until its rows come.

## The save dialog of a Secret hides its values until the user shows them

The editor of a Secret shows its values decoded, and others can see a dialog. As in the save
dialog of the keys, each value in the diff shows as dots, with its key, until a click on "Show
the values". The texts come from the YAML writer: a value is a line under `data:` or
`stringData:` with the lines below it. The copy of `kubectl apply` in the annotations hides: it
has each value, of `stringData` as plain text.

## The text of an editor waits for the answer of its save

The answer of a save is the new read and the new text, with the version of the server. An
edit during the save would be lost there, so the text takes no change from the click on Save
to the end of the save, and the dialog in between is modal. After a save whose result is not
known, the save reads the object and merges it, as after a conflict (design rule 6).

## Create and apply send the documents of a text in turn

kubectl sends the documents of a file in their sequence, so a Namespace exists before the
objects in it. Each document is a job of the Operations tab, and each job waits for the end of
the one before it; a failed job does not stop the next one, as in kubectl. A cancel ends a
wait. The tab lists the state of the job of each document.

## A document goes to the target namespace, and one of an other namespace does not go

The tab has a target cluster and namespace, as `kubectl --namespace`. A document with no
namespace goes to the target; a document of an other namespace does not go, with the reason, as
kubectl refuses it: no object goes to a namespace that the user did not choose. The app creates
the kinds of its sidebar, which give the path and the scope of a request; a document of an
other kind does not go.

## An apply is a server-side apply of the field manager fresnel, and a force asks first

kubectl apply on the client side needs the copy of the last apply in an annotation. A
server-side apply needs none: the server merges the fields of the document and names each
field that an other manager set in a conflict. The tab lists those fields with their managers,
and "Apply with force" asks with a dialog of its own before it takes them.

## Create or apply YAML is a tab of the dock with the text widget of the editor

A pasted file of many documents needs the colors, the search, the marks and the undo of the
editor, and the jobs of its run need a place that stays. Cmd+Shift+I opens the tab, I for
in; the quick search has the command too. The check of its text gives its documents on the
worker of the checks, so a frame parses nothing.

## The screen of a terminal is alacritty_terminal behind one fair lock

The model of a terminal is `alacritty_terminal`, pinned, with no PTY. The session parses the
output in chunks of 4 KiB under the fair lock of the screen, so a hidden tab takes its output
too. A frame copies the rows on the screen under the lock, after a change only, and paints the
copy with no lock: a frame waits one chunk at most, 0.6 to 1.6 ms in the spike. A copy for
each chunk costs more.

## The core holds the terminals of the dock

`CoreView::terminals` lists each terminal, and the dock has a tab for each one, next to the
log tabs, with the line of the state of its session. A terminal stays after the end of its
session, with its screen and its final state, until the user closes its tab: the end of a shell
is no reason to lose its output. A close is a command to the core, which ends the session.

## The widget gives the keys and the size to the terminal itself

The keys, a paste and a new size go into the handle of the terminal, and the session takes them
from there; the command queue of the core would add its wait to each key. The handle is shared
data with a limit, not a handle to the core: a full queue refuses input with a note. The
session gets the newest size only, so a drag of the dock sends no stream of sizes.

## A guard in front of the parser limits what the remote program controls

`vte` keeps an OSC sequence with no limit: 200 MiB after `ESC ] 0 ;` took 198 MiB. The guard
passes 4 KiB of each OSC sequence, so the stack of 4,096 titles holds 16 MiB at most, and 16
marks of zero width in a row, which the model would add to one cell with no limit. A title
keeps 200 characters with no control character, and OSC 52 cannot read or write the clipboard.

## The guard gives a repeat a limit and repeats no mark

`CSI Ps b` repeats the last character up to 65,535 times for 8 bytes: in the review, 323 bytes
put 2.6 million marks of zero width on one cell, and 4 KiB of repeats held the lock of the screen
for 120 ms. The guard ends each repeat with CAN and sends one of 2,048 characters at most, more
than ncurses repeats in a line, and none of a mark, as xterm.

## The terminal keeps no link (OSC 8)

A link gives each cell after it its own copy, and the history keeps it: in the review, 80 MB of
output with a link of 4 KiB for each cell held 80 MB in 100 lines, so a history of 10,000 lines
of 200 columns could hold 8 GB. The widget opens no link, so the guard passes only `8;` of a
link, which the parser ignores.

## Input goes in pieces of 16 KiB, and a paste above 64 KiB asks first

In the spike, a paste of 1 MiB in one frame made the API server lose the end of a shell; in
pieces of 16 KiB with a pause it arrived whole. The terminal gives the session its input in
pieces of 16 KiB, with a limit of 8 MiB. A paste above 64 KiB waits for a choice of the user:
pasted text runs as typed keys. The line of the tab shows the input that waits.

## Box drawing, block elements and braille are shapes

The characters from U+2500 to U+259F and the braille patterns are rectangles, curves and dots,
not glyphs: a glyph of Hack was small and left a gap between two rows at one pixel for each
point. A cell has whole pixels, so the lines of two rows and two columns join, and each stroke
of a double line turns into its own corner. The segments of each character come from its name.

## The terminal takes the bold face and a CJK font of the system

egui has no bold flag and no CJK glyph. The window adds Menlo Bold, which has the advance of
Hack, and Hiragino Sans GB on macOS, Microsoft YaHei on Windows, read in a few milliseconds at
its start; the platform module of `fresnel-ui` names the files. With no bold face, as in a view
test or on Windows, a bold run is painted two times one pixel apart.

## The terminal carries JetBrains Mono for the symbols that Hack has not

The fonts of egui have no `✓` and no `✗`, which test tools print, so they showed as boxes. The
app carries JetBrains Mono 2.304 Regular, a monospace font under the SIL Open Font License 1.1,
274 KB, after Hack in each family of the terminal: 335 more code points, such as the control
pictures and the APL marks. A subset would need a tool for fonts that the build does not have.

## A bell flashes the grid and the tab of its terminal for 0.25 s

The app plays no sound: a sound of each bell of a remote program, also of a tab that does not
show, would disturb more than it tells. The terminal counts the bells, and the tabs keep one
flash of each terminal for a new count, also of a tab that the dock does not show. Its tab and
grid read it, so a grid that shows later does not flash late. The BEL of a title is no bell.

## A terminal with the focus takes each key but those with Cmd

Ctrl+K deletes to the end of a line in a shell, `?` is text, and F6 is a key of `mc`. While a
terminal has the focus, the app keys act only with the Cmd key of macOS; on Windows, whose app
keys use Ctrl, the terminal takes them all. egui-winit turns Ctrl+C on Windows into a copy: with
no selection the terminal sends the byte of Ctrl+C, as Windows Terminal does. Shift+Delete, a
cut too, sends its key.

## The tests of the terminal feed recordings of busybox

`fixtures/terminal` of `fresnel-core` holds the output of `vi`, `top` and `ash` of busybox
1.36.1, the version of the test pods, recorded from `alpine:3.20` in a TTY of 80 x 24. The tests
feed it with no cluster and read the rows. A recording keeps each byte: `.gitattributes` marks
`*.bin` as binary, so no carriage return becomes a line end.

## A terminal session runs exec or attach on the stream, with the state on the tab

The session (`terminal/remote`) is one task on the stream of the gateway: exec for a shell, a
debug container or a node shell, attach for the main process. The socket ping proves the
connection, so a silent exec fails in its 15 s; the tab shows the state, and the status of the
process decides the final one. The core refuses a change of a read-only cluster.

## A closed tab ends the remote program: Ctrl-D, then a hangup through a second exec

A WebSocket close and a reset leave a shell in the pod (spike X11). On a close the session sends
Ctrl-D, waits 1 s, then closes. A shell of the app gets a hangup through a second exec to each
process that carries the session mark `FRESNEL_TERMINAL`, which the launch exported; a kill
follows for a process of `nohup`. An attach only closes: its process is not one of the app.

## The quit ends the programs of the terminals, 5 s at most

The stop of the task of a session left its shell in the pod, and the privileged pod of a node
shell on its node (terminal review). The quit sequence now closes each session first and waits
5 s at most: Ctrl-D and its wait of 1 s, the close of the stream, and the second exec, whose
hangup waits 1 s before its kill. After that limit, the journal has a warning.

## Each quit asks while a terminal or a forward runs, unless `ask_before_quit` is off

A close of the window and a quit of the app take one decision: the app ends at once, or the
question shows in the window, which comes back. The Quit item with `performClose:` worked only
for a key window: minimized, it was off and Cmd+Q did nothing, and the Dock sent `terminate:`
with no question. The item keeps `terminate:`, and the program adds `applicationShouldTerminate:`,
which winit leaves out, to the class of its delegate.

## A log out ends the app at once, and the shells get 5 s

A quit event of a log out, a restart or a shut down ends the app with no question. A question
would hold the end of the session until an answer, also of a user who is away, and with
`NSTerminateLater` the window would run in the modal loop of AppKit, which no test can open.
The quit sequence ends the shells in 5 s at most, as at each quit.

## The stop of a close runs in the logic of a frame, also of a hidden window

eframe runs no ui pass for a minimized window, only `App::logic`, so a close from the taskbar of
Windows ended the terminals and the forwards with no question. `Shell::logic` stops the close,
and it copies the state of the core only at a close. A minimized window then comes back to show
the question, which would show nowhere else.

## A shell that no stream reached ends at the close of its tab

A debug container runs its shell from its start, with an open input. When the attach to it
failed, nothing ended that shell (terminal review). The session now handles it as a shell after
a broken stream: the line tells that it can still run, and the close of the tab sends the hangup.
A close before the start of a node shell deletes its pod at once, after its create: a cut create
could leave the pod.

## An attach to a container with no input refuses the keys

The server takes no input for a container whose spec has no stdin, and the session dropped each
key with no sign (terminal review). The terminal now refuses a key and a paste with the reason,
which the tab shows, and counts each answer of its parser as lost.

## The terminal actions need the verbs of their requests

The gate of a terminal action asks the rules for each request of its session: a shell `create
pods/exec`, an attach `create pods/attach`, a debug container `patch pods/ephemeralcontainers` and
the attach, a node shell `create`, `create pods/attach` and `delete` of pods in the namespace of
its setting, which the view gives to `access::needs`. Before, a forbidden terminal showed as
possible and failed on its tab (terminal review).

## A debug container has the key Cmd+Alt+G

Shift+Cmd+G goes to the hit before in the search of an editor, and the keys of the command table
act before the widgets, so Debug container took that key from the editor when the terminal and
the editor met. Debug container has Cmd+Alt+G, next to the other changes that ask first; a node
shell keeps Cmd+Shift+J.

## A node shell is a privileged pod with nsenter, deleted at the end

A node shell creates a pod on the node (host PID, IPC and network, a toleration of each taint,
privileged) that runs `nsenter -t 1` into the node, as Freelens does. A debug container is an
ephemeral container that shares the process namespace of its target. Both ask first and a
read-only cluster refuses them. The session waits for the new container to run, with the step on
the line, and deletes the node shell pod when the tab closes.

## The container and the shell of a terminal are a choice

The container section of a pod has a Shell, an Attach and a Debug button for each container, and
the header action takes the first container; a node shell has none. The shells to try, in
sequence, and the images of a debug container and a node shell are settings (`[terminal]`): the
launch runs the first shell that exists, so a container with only `/bin/sh` works.

## The state of a warning comes from its live object, not from its time

An Event tells the last report of a problem; the cluster keeps it about an hour, and the
kubelet limits the repeats of a report. So an old warning looked current after its end (user
review). A rule of its kind and reason reads the live object: ongoing, unknown with the
reason, resolved, replaced or deleted. An end counts after the last report, for a restarted
container after 10 minutes of run: a crash loop runs it between reports.

## A warning of the kubelet with no report for 16 min is quiet

On k3s the kubelet let 25 warnings of a pod through, then one each 300 s: a problem that went
on came again within 310 s, a mount each 122 s. So a kubelet warning whose live object proves
neither, with no report of its object for 16 min (twice 5 min and the longest retry), most
likely ended. The scheduler left the Event of a waiting pod 10 min unchanged (a series each 30
min): other sources stay unknown.

## Quiet is evidence of an end, not a proof

A quiet warning is no proof: the live object proves neither state. So "quiet" is a state of
its own, muted, between "unknown" and "resolved", and "none ongoing" does not count it as an
end. The warnings of a pod share the turns of the recorder, and on k3s one waited 15 min while
its probe failed: a newer warning of the object, an index that is not current or a store that
dropped Events keeps it unknown.

## The silence of a kubelet counts only while its node is ready

A kubelet that is down, or that cannot reach the API server, sends no report while its problem
goes on, and its node turns not ready. So a warning about a pod or a node is quiet only while
that node is ready, and its 16 min count from the later of the last report and the start of
that readiness.

## The time limit of a probe can set its pace

The kubelet runs a probe again only after its last run ended, so a time limit longer than the
period sets the pace of its reports. The evidence of the pace takes the longer of the two, and a
probe that runs less often than each 125 s stays unknown.

## Only the recorder whose pace was measured gives evidence

The kubelet writes its Events with the recorder of core/v1: a source, a count and a last time,
which the measurement read. A recorder of events.k8s.io writes no source and a series, which
client-go sends again only each 30 min: on k3s the scheduler left one 10 min unchanged. So a
warning of the kubelet in that form stays unknown, and a newer one still takes the turn of the
other warnings of its object.

## The texts of the views have the font of the system

The light font of egui is thin next to the other apps of a Mac. The app reads the text font
of the system at its start (San Francisco on macOS, Segoe UI on Windows) and puts it first in
the proportional family; the fonts of egui stay behind it. The file is read, not carried, so
no license applies. A view test has the fonts of egui; the README pictures have those of the Mac.

## The size of the texts is a zoom of the whole window

At 100 percent, the texts of 13 points looked small next to the other apps of a Mac. The setting
`scale_percent` zooms the whole window, 115 percent by default, so the rows, the columns and the
dialogs keep their proportions; a change of the font sizes alone would cut texts in rows of a
fixed height. Cmd with + and - change it until the next start, and Cmd+0 goes back to the setting.
