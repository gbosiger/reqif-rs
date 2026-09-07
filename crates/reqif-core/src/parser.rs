//! Parser/sink scaffolding. No production parser is implemented yet; the event
//! vocabulary is not a complete document representation or validation protocol.

use crate::model::kinds::ReqIfNodeKind;
use crate::source::LoadedSource;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReqIfEvent {
    StartDocument,
    EndDocument,
    StartNode(ReqIfNodeKind),
}

pub trait EventSink {
    type Error;

    fn emit(&mut self, event: ReqIfEvent) -> Result<(), Self::Error>;
}

/// A parser chooses how to incorporate sink failures into its own error type.
pub trait Parser<S: EventSink> {
    type Error;

    fn parse(&mut self, source: &LoadedSource, event_sink: &mut S) -> Result<(), Self::Error>;
}

pub fn parse_reqif<P: Parser<S>, S: EventSink>(
    parser: &mut P,
    source: &LoadedSource,
    event_sink: &mut S,
) -> Result<(), P::Error> {
    parser.parse(source, event_sink)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, PartialEq, Eq)]
    struct SinkError;

    #[derive(Default)]
    struct RecordingSink {
        events: Vec<ReqIfEvent>,
        reject: bool,
    }

    impl EventSink for RecordingSink {
        type Error = SinkError;

        fn emit(&mut self, event: ReqIfEvent) -> Result<(), Self::Error> {
            if self.reject {
                return Err(SinkError);
            }
            self.events.push(event);
            Ok(())
        }
    }

    struct TestParser;

    impl<S: EventSink> Parser<S> for TestParser {
        type Error = S::Error;

        fn parse(&mut self, source: &LoadedSource, sink: &mut S) -> Result<(), Self::Error> {
            assert_eq!(source.buffer(), "<REQ-IF/>");
            sink.emit(ReqIfEvent::StartDocument)?;
            sink.emit(ReqIfEvent::StartNode(ReqIfNodeKind::Root))?;
            sink.emit(ReqIfEvent::EndDocument)
        }
    }

    #[test]
    fn generic_parser_delivers_events_and_borrows_source() {
        let source = LoadedSource::new("memory.reqif".into(), "<REQ-IF/>".into());
        let mut sink = RecordingSink::default();

        parse_reqif(&mut TestParser, &source, &mut sink).unwrap();

        assert_eq!(source.buffer(), "<REQ-IF/>");
        assert_eq!(
            sink.events,
            [
                ReqIfEvent::StartDocument,
                ReqIfEvent::StartNode(ReqIfNodeKind::Root),
                ReqIfEvent::EndDocument,
            ]
        );
    }

    #[test]
    fn generic_parser_propagates_sink_errors() {
        let source = LoadedSource::new("memory.reqif".into(), "<REQ-IF/>".into());
        let mut sink = RecordingSink {
            reject: true,
            ..Default::default()
        };

        assert_eq!(
            parse_reqif(&mut TestParser, &source, &mut sink),
            Err(SinkError)
        );
        assert!(sink.events.is_empty());
    }
}
