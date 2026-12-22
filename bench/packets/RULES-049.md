# standpoint/coordinator.py, lines 1365 to 2022, at commit 4b468c5291efde39b51033d6cfc61c14c48cd03c

Full file: https://raw.githubusercontent.com/oguirado/Standpoint/4b468c5291efde39b51033d6cfc61c14c48cd03c/standpoint/coordinator.py

```text
1365: def _browser_close_summary(native, host, names=_BROWSER_CLOSE_PHASES, survivors=False):
1366:     method = native.get("close_method")
1367:     if method not in ("graceful", "group_drain"):
1368:         return {}
1369:     summary = {"close_method": method}
1370:     phases = {}
1371:     reported = native.get("close_phases")
1372:     if not isinstance(reported, dict):
1373:         reported = {}
1374:     for name, phase, outcomes in (
1375:         *((name, reported.get(name), outcomes) for name, outcomes in names),
1376:         ("resident_exit", host.get("exit_wait"), ("exited", "expired")),
1377:     ):
1378:         if isinstance(phase, dict):
1379:             elapsed, outcome = phase.get("elapsed_ns"), phase.get("outcome")
1380:             if type(elapsed) is int and 0 <= elapsed < 2**64 and outcome in outcomes:
1381:                 phases[name] = {"elapsed_ns": elapsed, "outcome": outcome}
1382:                 if survivors and (killed := _close_survivors(phase.get("survivors"))) is not None:
1383:                     phases[name]["survivors"] = killed
1384:     if phases:
1385:         summary["close_phases"] = phases
1386:     return summary
1387: 
1388: 
1389: def _program_close_summary(native, host):
1390:     """Program close method and phases, naming each process that needed KILL."""
1391:     return _browser_close_summary(native, host, _PROGRAM_CLOSE_PHASES, survivors=True)
1392: 
1393: 
1394: _RESIDUAL_LABELS = {"process_group": "process group", "escaped_child": "escaped child"}
1395: 
1396: 
1397: def _program_close_residual(native):
1398:     """Name what a failed native Program close left, from its typed residual only."""
1399:     detail = native.get("detail") if isinstance(native, dict) else None
1400:     start = detail.find('{"cause":') if isinstance(detail, str) else -1
1401:     if start < 0:
1402:         return None
1403:     try:
1404:         report, _ = json.JSONDecoder().raw_decode(detail, start)
1405:     except ValueError:
1406:         return None
1407:     rows = report.get("residual")
1408:     if not isinstance(rows, list) or not rows:
1409:         return None
1410:     named = []
1411:     for row in rows:
1412:         kind = row.get("kind") if isinstance(row, dict) else None
1413:         if kind in _RESIDUAL_LABELS and _process_named(row.get("pid"), row.get("name")):
1414:             named.append(f"{_RESIDUAL_LABELS[kind]} {row.get('name') or 'unnamed'} (pid {row['pid']})")
1415:         elif kind == "private_display" and type(row.get("display")) is int:
1416:             named.append(f"private display :{row['display']}")
1417:         elif kind == "staging":
1418:             named.append("instance staging")
1419:         else:
1420:             return None
1421:     display = {"closed": "The private display is closed.",
1422:                "retained": "The shared private display stays with its other sessions."}.get(
1423:         report.get("display"), "The private display is still held.")
1424:     return {"stage": SESSION_CLOSE, "reason": "program_residual",
1425:             "next_action": ("Retry standpoint_session_close with a fresh request_id on the owning connection. "
1426:                             f"Still present: {', '.join(named)}. {display}")}
1427: 
1428: 
1429: def session_bus():
1430:     """The address of the caller's session bus, where the account's keyring service listens.
1431: 
1432:     The environment names it for a process started inside the desktop session. Otherwise the
1433:     bus the account's session runs on its runtime directory stands in, when it is there.
1434:     """
1435:     address = os.environ.get("DBUS_SESSION_BUS_ADDRESS")
1436:     if not address:
1437:         runtime = os.environ.get("XDG_RUNTIME_DIR")
1438:         socket = Path(runtime) / "bus" if runtime and Path(runtime).is_absolute() else None
1439:         if socket is not None and socket.is_socket():
1440:             address = "unix:path=" + str(socket)
1441:     # Only the one form the native route accepts is worth naming to it.
1442:     usable = isinstance(address, str) and address.startswith("unix:path=/") and "\0" not in address
1443:     return address if usable else None
1444: 
1445: 
1446: def persistent_store(*, create=False):
1447:     """Where Standpoint keeps the browser profiles of its own. A caller names a profile, never a path."""
1448:     config = os.environ.get("XDG_CONFIG_HOME")
1449:     base = Path(config) if config and Path(config).is_absolute() else Path.home() / ".config"
1450:     if create:
1451:         base.mkdir(mode=0o700, parents=True, exist_ok=True)
1452:     return base.resolve() / "standpoint" / "browser-profiles"
1453: 
1454: 
1455: def persistent_inventory():
1456:     """Name the persistent profiles and their state. No profile content is read."""
1457:     from standpoint._native import HostError, persistent_profiles
1458: 
1459:     try:
1460:         return {"profiles": [{"name": name, "state": state}
1461:                              for name, state in persistent_profiles(persistent_store())]}
1462:     except HostError as error:
1463:         return {"profiles": [], "reason": error.code}
1464:     except (OSError, RuntimeError):
1465:         return {"profiles": [], "reason": "persistent_profile_unavailable"}
1466: 
1467: 
1468: def open_browser(allocation, launch):
1469:     from standpoint import cli
1470: 
1471:     profile, executable, url = launch["profile"], launch["executable"], launch["url"]
1472:     if not isinstance(allocation, cli._DynamicAllocation):
1473:         return allocation.open(), None
1474:     if profile["mode"] == "fresh":
1475:         name = Path(executable).name
1476:         owned_url = url == "about:blank" or url.partition(":")[0].lower() in {"http", "https", "file"}
1477:         packaged = name in {"google-chrome", "google-chrome-stable"} or (
1478:             Path(executable).is_absolute() and name not in {"chromium", "chromium-browser"})
1479:         if not (owned_url and packaged):
1480:             return allocation.open(), None
1481: 
1482:     allocation.open_stage = "allocation"
1483:     root = profile.get("user_data_dir")
1484:     if profile["mode"] == "persistent":
1485:         try:
1486:             root = os.fspath(persistent_store(create=True) / profile["name"])
1487:         except (OSError, RuntimeError):
1488:             raise LaunchUnavailable("LAUNCH_FAILED") from LaunchUnavailable("persistent_profile_unavailable")
1489:     allocation._claim()
1490:     allocation.open_stage = "browser_identity"
1491:     runtime = cli.admit_native_runtime(cli.ROOT, cli._host_binary(), selected_release=allocation.selected_release)
1492:     try:
1493:         image = json.loads(runtime.module.browser_identity(executable))
1494:     except runtime.module.HostError as exc:
1495:         raise LaunchUnavailable(_OPEN_REFUSALS.get(exc.code, "LAUNCH_FAILED")) from exc
1496: 
1497:     allocation.open_stage = "display_reservation"
1498:     display, reservation = allocation.paths.enter_context(cli._reserve_display())
1499:     allocation.display = display
1500:     allocation.display_endpoint = f"display:{display[1:]}"
1501:     info = os.fstat(reservation.fileno())
1502:     allocation.resources["reservation"] = {"display": display, "dev": info.st_dev, "ino": info.st_ino}
1503:     allocation._record("reservation.json", status="starting")
1504:     allocation._check_paths()
1505:     allocation.open_stage = "resident_start"
1506:     allocation.resources["host"] = host = {}
1507:     client, _, allocation.incarnation = allocation.host.enter_context(
1508:         cli._owned_host(allocation.run, runtime=runtime, display_reservation=(display, reservation),
1509:                         evidence=host, temp_root=allocation.temp_root))
1510:     allocation._record("resident.json", status="starting")
1511:     allocation._check_paths()
1512:     allocation._check_reservation(reservation)
1513: 
1514:     allocation.open_stage = "browser_open"
1515:     if root is None and ":" not in profile.get("profile_id", ":"):
1516:         # A listed identity without a root names a profile of the account's own root.
1517:         root = os.fspath(_account_root())
1518:     request = {
1519:         "run": allocation.run_id,
1520:         "placement": {"kind": "new", "display": display, "screen": "1280x900x24"},
1521:         "executable_identity": image,
1522:         "browser_family": "chrome",
1523:         "profile_mode": profile["mode"],
1524:         "source_profile_identity": profile.get("profile_id"),
1525:         "user_data_dir": root,
1526:         "profile_label": profile.get("profile_label"),
1527:         "initial_url": url,
1528:         "requested_capabilities": ["observe", "click", "type", "key"],
1529:     }
1530:     # Only a clone of one of the account's own profiles may reach the session keyring, and only
1531:     # unless the caller opted out. A profile a handle seeded is not one of those, so no bus is
1532:     # named for it. The browser receives that bus through the native route, never from here.
1533:     if profile["mode"] == "private_clone":
1534:         request["secrets_access"] = profile.get("secrets_access", True)
1535:         if request["secrets_access"] and root is not None:
1536:             request["secrets_bus"] = session_bus()
1537:     try:
1538:         session = cli._attempt_open(allocation.receipt, client.open_owned_browser, request, program=request)
1539:     except runtime.module.HostError as exc:
1540:         native = _native_open_attempt(exc, *_BROWSER_OPEN_STAGES)
1541:         rolled_back = native.get("rollback_proved") is True
1542:         if rolled_back or (exc.rc == cli.REFUSED and (
1543:                 cli._open_refused(exc, program=request)
1544:                 or exc.code in _OPEN_REFUSALS
1545:                 or exc.code in _RESIDENT_OPEN_REFUSALS)):
1546:             allocation.receipt["open_attempt"]["outcome"] = "refused"
1547:             code = _OPEN_REFUSALS.get(exc.code, "LAUNCH_FAILED")
1548:             status = native.get("exit_status")
1549:             if code == "LAUNCHER_EXITED" and type(status) is int and status != 0:
1550:                 code = "LAUNCH_FAILED"
1551:             raise LaunchUnavailable(code) from exc
1552:         raise
1553:     allocation.session = session
1554:     allocation.open_stage = "browser_binding"
1555:     binding = cli._visual_session(session, allocation.incarnation, display, True)
1556:     allocation.binding = allocation.receipt["session"] = binding
1557:     require(binding["profile_mode"] == profile["mode"] and binding.get("profile_name") == profile.get("name") and
1558:             binding["effective_dependencies"]["chrome"]["image"] == image, "unproved Chrome executable or profile")
1559:     work = Path(host["work"]["path"])
1560:     auth = Path(binding["xauthority"])
1561:     require(auth.name == "Xauthority" and auth.parent.parent == work, "foreign Chrome display")
1562:     with cli._directory_fd(auth.parent) as fd:
1563:         allocation.resources["display_home"] = cli._resource_path(auth.parent, os.fstat(fd))
1564:     allocation._check_reservation(reservation)
1565:     allocation._check_paths()
1566:     allocation._record("allocation.json", status="open")
1567:     allocation.execute_raster = partial(_execute_edit, client, allocation.run_id)
1568:     return session, OwnedBrowser(session, binding)
1569: 
1570: 
1571: def _native_open_attempt(error, *stages):
1572:     detail = getattr(error, "detail", None)
1573:     if isinstance(detail, str):
1574:         try:
1575:             row = json.loads(detail)
1576:         except ValueError:
1577:             return {}
1578:         if isinstance(row, dict) and row.get("stage") in stages:
1579:             return row
1580:     return {}
1581: 
1582: 
1583: # Keep credential components and scalar exclusions in sync with the resident.
1584: _LAUNCH_SECRET_KEY = re.compile(
1585:     r"(?:^|[_-])(?:TOKENS?|SECRETS?|KEY|APIKEY|ACCESSTOKEN|AUTHTOKEN|REFRESHTOKEN|IDTOKEN|SESSIONTOKEN|"
1586:     r"CLIENTSECRET|PRIVATEKEY|PASS|PASSWD|PASSWORD|PASSPHRASE|AUTH|AUTHORIZATION|COOKIES?|"
1587:     r"CREDENTIALS?|BEARER|JWT)(?:$|[_-])",
1588:     re.ASCII | re.IGNORECASE,
1589: )
1590: _LAUNCH_SECRET_SCALAR = re.compile(
1591:     r"[0-9]|true|false|yes|no|on|off|none|null|auto|always|never|x11|wayland|tty|user|root",
1592:     re.ASCII | re.IGNORECASE,
1593: )
1594: _LAUNCH_STDERR_PLACEHOLDER = re.compile(
1595:     r"(?:--(?:user-data-dir|profile-directory)(?:=|[ \t]+))?\[(?:profile|home|runtime path|path|redacted|truncated)\]"
1596: )
1597: 
1598: 
1599: _LAUNCH_LOG_CONTROL = re.compile(r"[\x00-\x08\x0a-\x1f\x7f-\x9f\u200b-\u200f\u2028-\u202e\u2060-\u206f\ufeff]")
1600: _LAUNCH_LOG_WORD = re.compile(r"\s*(\S+)")
1601: _LAUNCH_LOG_HEADER = re.compile(
1602:     r"(?:authorization|proxy-authorization|api-key|x-api-key|x-auth-token|token|secret|pass|"
1603:     r"password|passwd|passphrase|cookie|set-cookie|credential|credentials|jwt):",
1604:     re.ASCII | re.IGNORECASE,
1605: )
1606: _SOCKET_LENGTH_DIAGNOSTIC = r"private socket path is [0-9]+ bytes \(limit [0-9]+ bytes\)"
1607: _CHROME_SOCKET_DIAGNOSTIC = re.compile(
1608:     rf"{_SOCKET_LENGTH_DIAGNOSTIC}|"
1609:     rf"Chrome TMPDIR /[^;]+: {_SOCKET_LENGTH_DIAGNOSTIC}; "
1610:     rf"no short private directory under XDG_RUNTIME_DIR (?:<unset>|/[^;]+) or /[^;]+"
1611:     rf"(?:; /[^;]+: {_SOCKET_LENGTH_DIAGNOSTIC})*"
1612: )
1613: 
1614: 
1615: def _strip_launch_log_escapes(line):
1616:     # Match environment.rs::StderrEscape. Each line starts in the text state.
1617:     if b"\x1b" not in line:
1618:         return line
1619:     clean = bytearray()
1620:     state = "text"
1621:     for byte in line:
1622:         match state, byte:
1623:             case "text", 0x1B:
1624:                 state = "escape"
1625:             case "text", _:
1626:                 clean.append(byte)
1627:             case "escape", 0x5B:  # [
1628:                 state = "sequence"
1629:             case "escape", 0x5D | 0x50 | 0x58 | 0x5E | 0x5F:  # ] P X ^ _
1630:                 state = "control"
1631:             case "escape", _ if 0x20 <= byte <= 0x2F:
1632:                 state = "sequence"
1633:             case "sequence", _ if 0x20 <= byte <= 0x3F:
1634:                 continue
1635:             case ("control" | "control_escape"), 0x07:
1636:                 state = "text"
1637:             case "control_escape", 0x5C:  # Backslash ends an ESC-prefixed string terminator.
1638:                 state = "text"
1639:             case ("control" | "control_escape"), 0x1B:
1640:                 state = "control_escape"
1641:             case ("control" | "control_escape"), _:
1642:                 state = "control"
1643:             case _, 0x1B:
1644:                 state = "escape"
1645:             case _:
1646:                 state = "text"
1647:     return clean
1648: 
1649: 
1650: def _launch_log_spans(line, roots):
1651:     # Resident startup output has not passed through the native launch stderr redactor.
1652:     # Apply its profile, credential and path rules before publishing the diagnostic.
1653:     home_roots = ["/home", *(root for root, label in roots.items() if label == "[home]")]
1654:     runtime_roots = ["/tmp", "/var/tmp", "/run", *(root for root, label in roots.items() if label == "[runtime path]")]
1655: 
1656:     def path_root(value, root):
1657:         return value.startswith(root) and (
1658:             len(value) == len(root) or value[len(root)].isspace() or value[len(root)] in "/:,)]}'\"")
1659: 
1660:     offset = 0
1661:     profile_value = secret_value = False
1662:     while match := _LAUNCH_LOG_WORD.match(line, offset):
1663:         end = offset = match.end()
1664:         word = match[1].lstrip("([{")
1665:         leading = end - len(word)
1666:         key, equals, value = word.partition("=")
1667:         if not equals or not re.fullmatch(r"[a-zA-Z0-9_-]+", key):
1668:             key, value = "", word
1669:         start = end - len(value)
1670:         content = line[start:]
1671:         quoted = content.startswith(("'", '"'))
1672:         if quoted:
1673:             close = re.search(r"(?<!\\)" + content[0], content[1:])
1674:             stop = start + (close.end() + 1 if close else len(content))
1675:             raw = line[start + 1:stop - bool(close)]
1676:         else:
1677:             root_size = max((len(root) for root in roots if path_root(content, root)), default=0)
1678:             stop = start + root_size + len(re.match(r"\S*", content[root_size:])[0])
1679:             raw = line[start:stop]
1680:         value = raw.rstrip(".,:)]};")
1681:         path = None
1682:         if any(path_root(value, root) for root in home_roots):
1683:             path = "[home]"
1684:         elif any(path_root(value, root) for root in runtime_roots):
1685:             path = "[runtime path]"
1686:         if path is None and (re.search(r"\\|%2[fF]|%5[cC]", value) or (
1687:                 "/" in value and not re.fullmatch(r"[^/]*:[0-9]{4}/[0-9]{6}\.[0-9]{6}:.*", value))):
1688:             path = "[path]"
1689:         token = (not value.startswith("--") and re.fullmatch(r"[a-zA-Z0-9_-]{24,}", value)
1690:                  and (re.search(r"[0-9]", value) or re.search(r"[a-z]", value) and re.search(r"[A-Z]", value)))
1691:         scheme = word.lower() in {"basic", "bearer"}
1692:         assignment = re.fullmatch(r"[A-Z_][A-Z_0-9]*", key) or (
1693:             key != "--password-store" and _LAUNCH_SECRET_KEY.search(key))
1694:         redact = assignment or secret_value and not scheme or token
1695:         secret_value = secret_value and scheme or word.lower() == "bearer" or (
1696:             path is None and _LAUNCH_LOG_HEADER.fullmatch(word))
1697:         profile = profile_value
1698:         profile_value = word in {"--user-data-dir", "--profile-directory"}
1699:         if profile_value:
1700:             yield leading, end, word
1701:         if key in {"--user-data-dir", "--profile-directory"}:
1702:             first, label = leading, f"{key}=[profile]"
1703:         elif profile:
1704:             first, label = start, "[profile]"
1705:         elif redact:
1706:             first, label = leading, "[redacted]"
1707:         else:
1708:             first, label = start, path
1709:         if label:
1710:             yield first, stop - (0 if quoted else len(raw) - len(value)), label
1711:             offset = stop
1712: 
1713: 
1714: def _redact_launch_environment(tail, *, raw_log=False):
1715:     # The resident receives a restricted environment. Check the MCP process's values here.
1716:     env = os.environ.copy()
1717:     # Keep resident placeholders intact while finding paths and secrets in the original text.
1718:     spans = [(match.start(), match.end(), match[0]) for match in _LAUNCH_STDERR_PLACEHOLDER.finditer(tail)]
1719:     roots = {env.get(key, "").rstrip("/"): label for key, label in (
1720:         ("XDG_RUNTIME_DIR", "[runtime path]"), ("TMPDIR", "[runtime path]"), ("HOME", "[home]"),
1721:     )}
1722:     roots.pop("", None)
1723:     if raw_log:
1724:         spans.extend(_launch_log_spans(tail, roots))
1725:     for path in sorted(roots, key=len, reverse=True):
1726:         root = re.escape(path)
1727:         quoted = rf"""(?P<quote>["']){root}(?:/(?:(?!(?P=quote))[^\n])*)?(?P=quote)"""
1728:         bare = rf"""(?<![\w./-]){root}(?:/[^\s"'<>;,]*)?(?=$|[\s"'<>;,.\]:)])"""
1729: 
1730:         for match in re.finditer(f"{quoted}|{bare}", tail):
1731:             end = match.end() if match["quote"] is not None else match.start() + len(match[0].rstrip(".,:)]}"))
1732:             spans.append((match.start(), end, roots[path]))
1733: 
1734:     secrets = {part for key, value in env.items() if _LAUNCH_SECRET_KEY.search(key)
1735:                for part in map(str.strip, value.splitlines()) if part and not _LAUNCH_SECRET_SCALAR.fullmatch(part)}
1736:     if secrets:
1737:         parts = (re.escape(part) if len(part) >= 4 else rf"(?<![^\W_]){re.escape(part)}(?![^\W_])"
1738:                  for part in sorted(secrets, key=len, reverse=True))
1739:         spans.extend((match.start(1), match.end(1), "[redacted]")
1740:                      for match in re.finditer(r"(?=(" + "|".join(parts) + r"))", tail))
1741: 
1742:     merged = []
1743:     for start, end, label in sorted(spans, key=lambda span: (span[0], -span[1])):
1744:         if not merged or start >= merged[-1][1]:
1745:             merged.append((start, end, label))
1746:         elif end > merged[-1][1]:
1747:             merged[-1] = (merged[-1][0], end, "[redacted]")
1748:     clean = []
1749:     copied = 0
1750:     for start, end, label in merged:
1751:         clean.extend((tail[copied:start], label))
1752:         copied = end
1753:     clean.append(tail[copied:])
1754:     return "".join(clean).encode("utf-8", "replace")[:512].decode("utf-8", "ignore").rstrip()
1755: 
1756: 
1757: def _launch_stderr_fields(native, reason):
1758:     if "child_stderr_tail" not in native:
1759:         return {}
1760:     tail = native["child_stderr_tail"]
1761:     if isinstance(tail, str) and tail.count("\n") < 3 and len(tail.encode("utf-8", "surrogatepass")) <= 512:
1762:         return {"child_stderr_tail": _redact_launch_environment(tail)}
1763:     return {"child_stderr_tail": None, "launch_reason": reason}
1764: 
1765: 
1766: def _launch_reason(native, fallback):
1767:     reason = native.get("reason")
1768:     if reason == "not_captured":
1769:         reason = native.get("launch_reason")
1770:     if isinstance(reason, str) and reason in _LAUNCH_NATIVE_REASONS:
1771:         return reason
1772:     return fallback
1773: 
1774: 
1775: def _program_candidate(native):
1776:     stage, reason = native.get("candidate_stage"), native.get("candidate_reason")
1777:     if isinstance(stage, str) and isinstance(reason, str) and reason in _PROGRAM_CANDIDATES.get(stage, ()):
1778:         return {"candidate_stage": stage, "candidate_reason": reason}
1779:     return {}
1780: 
1781: 
1782: def _launch_recovery(reason):
1783:     return _LAUNCH_RECOVERY.get(reason) or (remedy(reason) or {}).get("next_action")
1784: 
1785: 
1786: def _record_open_attempt(allocation, cause, public, native):
1787:     receipt = getattr(allocation, "receipt", None)
1788:     if not isinstance(receipt, dict):
1789:         return
1790:     previous = receipt.get("open_attempt", {})
1791:     pending = receipt.get("open_started") or getattr(allocation, "rollback_unproved", False)
1792:     outcome = previous.get("outcome", "UNCERTAIN_OUTCOME" if pending else "refused")
1793:     attempt = {**public, "code": public["reason"], "rc": getattr(cause, "rc", None), "outcome": outcome}
1794:     if os_cause := wire.os_cause(native.get("cause")):
1795:         attempt["cause"] = os_cause
1796:     receipt["open_attempt"] = attempt
1797: 
1798: 
1799: def _resident_log_fields(allocation):
1800:     missing = {"host_log_tail": None, "host_log_tail_reason": "not_captured"}
1801:     run_fd = getattr(allocation, "run_fd", None)
1802:     if run_fd is None:
1803:         return missing
1804:     try:
1805:         flags = os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK
1806:         fd = os.open("standpoint-host.log", flags, dir_fd=run_fd)
1807:         try:
1808:             info = os.fstat(fd)
1809:             if not stat.S_ISREG(info.st_mode) or info.st_uid != os.getuid() or info.st_nlink != 1:
1810:                 return missing
1811:             # Keep one extra byte to identify a clipped path or secret at the boundary.
1812:             offset = max(0, info.st_size - 8193)
1813:             raw = os.pread(fd, 8193, offset)
1814:         finally:
1815:             os.close(fd)
1816:     except OSError:
1817:         return missing
1818:     if offset or len(raw) > 8192:
1819:         raw = raw[1:] if raw.startswith(b"\n") else b"[truncated]\n" + raw.partition(b"\n")[2]
1820:     lines = []
1821:     remaining = 512
1822:     for line in reversed(raw.split(b"\n")):
1823:         line = _LAUNCH_LOG_CONTROL.sub("", _strip_launch_log_escapes(line).decode("utf-8", "replace")).strip()
1824:         if not line:
1825:             continue
1826:         tail = _redact_launch_environment(line, raw_log=True)
1827:         tail = tail.encode()[:remaining].decode("utf-8", "ignore")
1828:         if not tail:
1829:             break
1830:         lines.append(tail)
1831:         remaining -= len(tail.encode()) + 1
1832:         if remaining <= 0 or len(lines) == 3:
1833:             break
1834:     return {"host_log_tail": "\n".join(reversed(lines))} if lines else missing
1835: 
1836: 
1837: def _browser_open_failure(allocation, launch, error):
1838:     cause = error.__cause__ if isinstance(error, LaunchUnavailable) and error.__cause__ else error
1839:     stage = getattr(allocation, "open_stage", "allocation")
1840:     raw = getattr(cause, "code", None)
1841:     fallback = "launch_failed"
1842:     if isinstance(cause, (NativeRuntimeError, LaunchUnavailable)):
1843:         fallback = _reason(raw.lower() if isinstance(raw, str) else None, fallback)
1844:     reason = _launch_reason({"reason": raw}, fallback)
1845:     exit_status = None
1846:     if stage == "display_reservation":
1847:         if type(cause) is wire.WireError and str(cause) == "no unused private display":
1848:             raw = "display_unavailable"
1849:         if isinstance(raw, str):
1850:             reason = _DISPLAY_OPEN_REASONS.get(raw, reason)
1851:     if stage == "resident_start":
1852:         exit_status = getattr(allocation, "resources", {}).get("host", {}).get("returncode")
1853:     native = _native_open_attempt(cause, *_BROWSER_OPEN_STAGES, "program_open")
1854:     if native:
1855:         stage = "browser_launch" if native["stage"] == "program_open" else native["stage"]
1856:         reason = _launch_reason(native, reason)
1857:         if type(native.get("exit_status")) is int:
1858:             exit_status = native["exit_status"]
1859:     public = {"executable": Path(launch["executable"]).name, "argv_class": launch["profile"]["mode"],
1860:               "stage": stage, "reason": reason, "exit_status": exit_status}
1861:     if stage == "resident_start":
1862:         public.update(_resident_log_fields(allocation))
1863:     public.update(_launch_stderr_fields(native, reason))
1864:     diagnostic = native.get("detail")
1865:     if stage == "browser_launch" and isinstance(diagnostic, str) and diagnostic:
1866:         if (reason == "socket_path_too_long" and not _LAUNCH_LOG_CONTROL.search(diagnostic)
1867:                 and _CHROME_SOCKET_DIAGNOSTIC.fullmatch(diagnostic)):
1868:             # The native socket-length diagnostic names the roots the caller can shorten.
1869:             public["next_action"] = diagnostic
1870:         elif reason in {"runtime", "staging_replaced", "staging_parent_unproved", "staging_cleanup_unproved"}:
1871:             clean = _LAUNCH_LOG_CONTROL.sub("", _strip_launch_log_escapes(diagnostic.encode("utf-8", "replace"))
1872:                                             .decode("utf-8", "replace"))
1873:             if redacted := _redact_launch_environment(clean, raw_log=True):
1874:                 public["next_action"] = redacted
1875:     category = error.code if isinstance(error, LaunchUnavailable) else "LAUNCH_FAILED"
1876:     public.setdefault("next_action", _launch_recovery(reason) or _launch_recovery(category) or "inspect_session")
1877:     if (stage in {"browser_launch", "cdp_attach", "profile_source", "profile_clone", "profile_prepare"}
1878:             and (exit_status is None or "child_stderr_tail" in public) and (os_cause := wire.os_cause(native.get("cause")))):
1879:         public["cause"] = os_cause
1880:     _record_open_attempt(allocation, cause, public, native)
1881:     return public
1882: 
1883: 
1884: def _vm_open_failure(allocation, cause, detail, code):
1885:     detail = dict(detail) if detail is not None else {
1886:         "stage": "vm_binding", "executable": "remote-viewer", "argv_class": "prepared_vm", "exit_status": None,
1887:     }
1888:     raw = detail.get("reason", getattr(cause, "code", None))
1889:     reason = raw.lower() if isinstance(raw, str) else None
1890:     if reason not in _VM_OPEN_REASONS:
1891:         fallback = {"vm_registration": "vm_launch_unavailable", "vm_viewer": "viewer_startup_unproved"}
1892:         fallback = fallback.get(detail["stage"], "vm_identity_unproved")
1893:         if isinstance(cause, NativeRuntimeError) or reason in _LAUNCH_NATIVE_REASONS:
1894:             reason = _reason(reason, fallback)
1895:         else:
1896:             reason = fallback
1897:     detail["reason"] = reason
1898:     if action := _launch_recovery(reason):
1899:         detail["next_action"] = action
1900:     elif not detail.get("next_action"):
1901:         detail["next_action"] = _launch_recovery(code) or "inspect_session"
1902:     _record_open_attempt(allocation, cause, detail, {})
1903:     return detail
1904: 
1905: 
1906: class OwnedBrowser:
1907:     def __init__(self, session, binding):
1908:         self.session = session
1909:         self.tabs = None
1910:         self.text_receiver = None
1911:         self.clipboard_receiver = False
1912:         self.modal = False
1913:         self.handoff = False
1914:         self.first_paint_pending = False
1915:         self.paint_pending = False
1916:         self.download_targets = frozenset()
1917:         self.download_blocked = False
1918:         self.profile = {"profile_id": binding["profile_id"], "profile_mode": binding["profile_mode"]}
1919:         if "profile_name" in binding:
1920:             self.profile["profile_name"] = binding["profile_name"]
1921:         # The native receipt field of the keyring route's end, when the browser has a route receipt.
1922:         self.removal = None
1923:         if "clone" in binding:
1924:             clone = binding["clone"]
1925:             self.profile["clone"] = {key: clone[key] for key in (
1926:                 "source_profile_id", "source_inventory_profile_id", "source_label", "method", "files",
1927:                 "logical_bytes", "reflink_files", "copied_files", "excluded_entries", "skipped_files",
1928:                 "unstable_files", "elapsed_ns",
1929:             )}
1930:             access = clone["source_access"]
1931:             self.profile["clone"]["source_access"] = {key: access[key] for key in (
1932:                 "entries_read", "read_only", "no_follow", "write_attempts", "create_attempts",
1933:                 "credential_entries_copied", "credential_entries_skipped",
1934:                 "user_data_dir_is_clone", "samples", "source_fd_count", "scan_complete",
1935:             )}
1936:         # The keyring route as the native receipt describes it: its grant, its scope and what
1937:         # says whether a refused sign-in is a keyring matter. No bus address and no message.
1938:         if isinstance(binding.get("secrets"), dict):
1939:             secrets = binding["secrets"]
1940:             self.profile["secrets"] = {key: deepcopy(secrets[key]) for key in _SECRETS if key in secrets}
1941:             self.removal = ("secrets", _SECRETS_REMOVAL)
1942: 
1943:     def observe(self, frame):
1944:         self.tabs = None
1945:         self.text_receiver = None
1946:         self.clipboard_receiver = False
1947:         self.modal = False
1948:         self.handoff = False
1949:         self.first_paint_pending = False
1950:         self.paint_pending = False
1951:         self.download_targets = frozenset()
1952:         self.download_blocked = False
1953:         projection = json.loads(self.session.browser_observe(frame["frame_id"]))
1954:         require(projection["publication"] == frame["frame_id"] and
1955:                 projection["sequence"] == frame["sequence"] and
1956:                 wire.sha256(projection["document_id"]), "foreign Chrome publication")
1957:         rows = projection["targets"]
1958:         self.download_targets = frozenset(row["id"] for row in rows
1959:                                           if row.get("blocked_reason") == "download_unproved")
1960:         self.download_blocked = bool(self.download_targets)
1961:         self.text_receiver = projection.get("text_receiver")
1962:         self.clipboard_receiver = projection.get("clipboard_receiver") is True
1963:         targets = tuple(public_target(row["id"], row["role"], row["name"], row["box"], enabled=row["enabled"],
1964:                                       focused=row["focused"], editable=row["editable"], source="cdp",
1965:                                       actions=row["actions"] if row["enabled"] else [], select=row.get("select"))
1966:                         for row in rows)
1967:         if projection.get("modal") is True:
1968:             require(len(targets) == 1 and targets[0]["role"] == "dialog" and targets[0]["focused"]
1969:                     and targets[0]["name"] in _DIALOG_KINDS
1970:                     and set(targets[0]["actions"]) <= {"key"}, "invalid Chrome dialog publication")
1971:             self.modal = True
1972:         elif "tabs" in projection:
1973:             self.tabs = projection
1974:         self.handoff = not self.modal and projection.get("handoff") is True
1975:         self.first_paint_pending = not self.modal and projection.get("first_paint_pending") is True
1976:         self.paint_pending = not self.modal and projection.get("paint_pending") is True
1977:         return projection["document_id"], targets
1978: 
1979:     @staticmethod
1980:     def blocks_visual_key(action, *, owned):
1981:         if action["kind"] != "key_visible":
1982:             return False
1983:         keysym = action["keysym"].lower()
1984:         return keysym == "ctrl+d" or (owned and keysym in {"alt+f4", "alt+up"})
1985: 
1986:     @staticmethod
1987:     def tab_command(observation, action):
1988:         tabs = getattr(observation, "browser_tabs", None)
1989:         kind = action["kind"]
1990:         if kind == "key_visible":
1991:             keysym = action["keysym"].lower()
1992:             operation = _TAB_KEYS.get(keysym)
1993:             if operation is not None:
1994:                 return operation, dict(kind="tab_key", target=observation.document_id, keysym=keysym)
1995:         if (kind == "type_visible" and tabs is not None and tabs["tab_url"]
1996:                 and "\t" not in action["text"]
1997:                 and re.match(r"[A-Za-z][A-Za-z0-9+.-]*:", action["text"])):
1998:             return "navigate", dict(kind="tab_url", target=observation.document_id, url=action["text"])
1999:         return None
2000: 
2001:     @staticmethod
2002:     def select_key(observation, keysym):
2003:         return keysym in _BROWSER_SELECT_KEYS and any(
2004:             row["focused"] and "select" in row and "key" in row["actions"] for row in observation.targets)
2005: 
2006:     @staticmethod
2007:     def edit_target(observation, kind, region=None):
2008:         if getattr(observation, "browser_modal", False):
2009:             return False
2010:         fields = [row for row in observation.targets if row["focused"] and row["enabled"]
2011:                   and row["editable"] and "select" not in row and kind in row["actions"]]
2012:         if len(fields) != 1:
2013:             return False
2014:         if kind == "type" and not fields[0]["id"].startswith("datalist-"):
2015:             return False
2016:         if region is None:
2017:             return True
2018:         left, top, width, height = (fields[0]["box"][key] for key in _REGION_KEYS)
2019:         x, y, w, h = (region[key] for key in _REGION_KEYS)
2020:         return x <= left and y <= top and left + width <= x + w and top + height <= y + h
2021: 
2022:     @classmethod
```
