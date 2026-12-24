use super::*;

const CFG: &str = "
(defcfg process-unmapped-keys yes)
(defsrc)
(deflayer base)
(defvirtualkeys
  rec (dynamic-macro-record 1)
  play (dynamic-macro-play 1)
  stop dynamic-macro-record-stop
  stop-truncate (dynamic-macro-record-stop-truncate 1)
)
";

#[test]
fn ending_an_empty_recording_does_not_panic() {
    // Virtual keys can start and end a recording without any key event in between.
    for end in ["rec", "stop", "stop-truncate"] {
        let result = simulate(
            CFG,
            format!("vk:rec:tap t:10 vk:{end}:tap t:10 vk:play:tap t:10 d:a t:10 u:a t:10")
                .as_str(),
        )
        .no_time();
        assert_eq!("out:↓A out:↑A", result, "recording ended with {end}");
    }
}
