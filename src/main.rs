#[cfg_attr(
    not(test),
    expect(dead_code, reason = "サブコマンドが使い始めるまで呼び出し元が無い")
)]
#[cfg_attr(
    test,
    allow(dead_code, reason = "単体のテストが使わない公開の項目がある")
)]
mod config;
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "サブコマンドが使い始めるまで呼び出し元が無い")
)]
#[cfg_attr(
    test,
    allow(dead_code, reason = "単体のテストが使わない公開の項目がある")
)]
mod frontmatter;
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "サブコマンドが使い始めるまで呼び出し元が無い")
)]
#[cfg_attr(
    test,
    allow(dead_code, reason = "単体のテストが使わない公開の項目がある")
)]
mod load;
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "サブコマンドが使い始めるまで呼び出し元が無い")
)]
#[cfg_attr(
    test,
    allow(dead_code, reason = "単体のテストが使わない公開の項目がある")
)]
mod outturn;
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "サブコマンドが使い始めるまで呼び出し元が無い")
)]
#[cfg_attr(
    test,
    allow(dead_code, reason = "単体のテストが使わない公開の項目がある")
)]
mod sara;
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "サブコマンドが使い始めるまで呼び出し元が無い")
)]
#[cfg_attr(
    test,
    allow(dead_code, reason = "単体のテストが使わない公開の項目がある")
)]
mod terminal;
#[cfg(test)]
mod testutil;
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "サブコマンドが使い始めるまで呼び出し元が無い")
)]
#[cfg_attr(
    test,
    allow(dead_code, reason = "単体のテストが使わない公開の項目がある")
)]
mod time;

fn main() {}
