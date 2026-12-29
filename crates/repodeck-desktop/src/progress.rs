//! Política pura de coalescing/throttle de eventos de progresso de download.
//!
//! Eventos ativos são aplicados no máximo a cada `window` (ex.: 10 Hz), sempre
//! preservando o mais recente; eventos terminais (`active == false`) são
//! aplicados imediatamente e descartam qualquer flush pendente.

use std::time::Duration;

use repodeck_domain::models::ProgressResponse;

/// Ação decidida para um evento de progresso recebido.
#[derive(Debug, Clone)]
pub enum ProgressAction {
    /// Aplicar e notificar a UI agora.
    Apply(ProgressResponse),
    /// Guardado como pendente; agendar um flush após `delay` (se ainda não houver timer armado).
    Wait(Duration),
}

/// Coalescedor determinístico de `ProgressResponse` (usa tempo monotônico injetado).
#[derive(Debug)]
pub struct ProgressCoalescer {
    window: Duration,
    last_emit: Option<Duration>,
    pending: Option<ProgressResponse>,
}

impl ProgressCoalescer {
    pub fn new(window: Duration) -> Self {
        Self {
            window,
            last_emit: None,
            pending: None,
        }
    }

    /// Decide o que fazer com um novo evento no instante `now`.
    pub fn on_event(&mut self, event: ProgressResponse, now: Duration) -> ProgressAction {
        if !event.active {
            self.pending = None;
            self.last_emit = None;
            return ProgressAction::Apply(event);
        }
        match self.last_emit {
            None => {
                self.last_emit = Some(now);
                ProgressAction::Apply(event)
            }
            Some(last) => {
                let elapsed = now.saturating_sub(last);
                if self.pending.is_none() && elapsed >= self.window {
                    self.last_emit = Some(now);
                    ProgressAction::Apply(event)
                } else {
                    self.pending = Some(event);
                    let due = last + self.window;
                    ProgressAction::Wait(due.saturating_sub(now))
                }
            }
        }
    }

    /// Retira o pendente no instante do flush, se houver.
    pub fn flush(&mut self, now: Duration) -> Option<ProgressResponse> {
        let event = self.pending.take()?;
        self.last_emit = Some(now);
        Some(event)
    }

    pub fn has_pending(&self) -> bool {
        self.pending.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn active(downloaded: u64) -> ProgressResponse {
        ProgressResponse {
            active: true,
            name: Some("acme/repo".into()),
            phase: Some("downloading".into()),
            downloaded,
            total: Some(1000),
            percent: Some((downloaded as f64) / 10.0),
        }
    }

    fn terminal(phase: &str) -> ProgressResponse {
        ProgressResponse {
            active: false,
            name: Some("acme/repo".into()),
            phase: Some(phase.into()),
            ..ProgressResponse::default()
        }
    }

    fn ms(v: u64) -> Duration {
        Duration::from_millis(v)
    }

    fn assert_apply(action: ProgressAction, active: bool, downloaded: u64) -> ProgressResponse {
        match action {
            ProgressAction::Apply(event) => {
                assert_eq!(event.active, active);
                assert_eq!(event.downloaded, downloaded);
                event
            }
            ProgressAction::Wait(d) => panic!("esperava Apply, veio Wait({d:?})"),
        }
    }

    fn assert_wait(action: ProgressAction, expected: Duration) {
        match action {
            ProgressAction::Wait(d) => assert_eq!(d, expected),
            ProgressAction::Apply(_) => panic!("esperava Wait({expected:?}), veio Apply"),
        }
    }

    #[test]
    fn primeiro_evento_aplica_imediatamente_e_burst_coalesce() {
        let mut c = ProgressCoalescer::new(ms(100));
        assert_apply(c.on_event(active(0), ms(0)), true, 0);
        assert_wait(c.on_event(active(10), ms(10)), ms(90));
        assert_wait(c.on_event(active(20), ms(30)), ms(70));
        assert_wait(c.on_event(active(30), ms(99)), ms(1));
        let flushed = c.flush(ms(100)).expect("pendente");
        assert_eq!(flushed.downloaded, 30);
        assert!(!c.has_pending());
        assert!(c.flush(ms(101)).is_none());
    }

    #[test]
    fn respeita_janela_de_10hz_apos_flush() {
        let mut c = ProgressCoalescer::new(ms(100));
        assert_apply(c.on_event(active(0), ms(0)), true, 0);
        assert_wait(c.on_event(active(10), ms(50)), ms(50));
        assert_eq!(c.flush(ms(100)).unwrap().downloaded, 10);
        assert_wait(c.on_event(active(20), ms(120)), ms(80));
        assert_eq!(c.flush(ms(200)).unwrap().downloaded, 20);
        assert_apply(c.on_event(active(30), ms(300)), true, 30);
    }

    #[test]
    fn terminal_aplica_imediatamente_e_descarta_pendente() {
        let mut c = ProgressCoalescer::new(ms(100));
        assert_apply(c.on_event(active(0), ms(0)), true, 0);
        assert_wait(c.on_event(active(50), ms(20)), ms(80));
        assert!(c.has_pending());
        let done = assert_apply(c.on_event(terminal("done"), ms(30)), false, 0);
        assert_eq!(done.phase.as_deref(), Some("done"));
        assert!(!c.has_pending());
        assert!(c.flush(ms(100)).is_none());
        assert_apply(c.on_event(active(0), ms(110)), true, 0);
    }

    #[test]
    fn terminal_erro_tambem_descarta_pendente() {
        let mut c = ProgressCoalescer::new(ms(100));
        assert_apply(c.on_event(active(0), ms(0)), true, 0);
        assert_wait(c.on_event(active(10), ms(10)), ms(90));
        let err = assert_apply(c.on_event(terminal("error"), ms(20)), false, 0);
        assert_eq!(err.phase.as_deref(), Some("error"));
        assert!(!c.has_pending());
    }

    #[test]
    fn rajada_de_1s_gera_no_maximo_11_atualizacoes() {
        let mut c = ProgressCoalescer::new(ms(100));
        let mut applied = 0usize;
        let mut pending_since_flush = false;
        for step in 0..100u64 {
            let now = ms(step * 10);
            if pending_since_flush && now.as_millis().is_multiple_of(100) {
                if c.flush(now).is_some() {
                    applied += 1;
                }
                pending_since_flush = false;
            }
            match c.on_event(active(step), now) {
                ProgressAction::Apply(_) => applied += 1,
                ProgressAction::Wait(_) => pending_since_flush = true,
            }
        }
        assert!(applied <= 11, "aplicou {applied} atualizações em 1s");
        assert!(applied >= 10);
    }
}
