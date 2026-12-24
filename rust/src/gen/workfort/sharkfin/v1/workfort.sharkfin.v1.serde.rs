// @generated
impl serde::Serialize for A2uiCard {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.messages.is_some() {
            len += 1;
        }
        if self.revision != 0 {
            len += 1;
        }
        if !self.surface_id.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.sharkfin.v1.A2UICard", len)?;
        if let Some(v) = self.messages.as_ref() {
            struct_ser.serialize_field("messages", v)?;
        }
        if self.revision != 0 {
            struct_ser.serialize_field("revision", &self.revision)?;
        }
        if !self.surface_id.is_empty() {
            struct_ser.serialize_field("surfaceId", &self.surface_id)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for A2uiCard {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "messages",
            "revision",
            "surfaceId",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Messages,
            Revision,
            SurfaceId,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "messages" => Ok(GeneratedField::Messages),
                            "revision" => Ok(GeneratedField::Revision),
                            "surfaceId" => Ok(GeneratedField::SurfaceId),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = A2uiCard;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.sharkfin.v1.A2UICard")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<A2uiCard, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut messages__ = None;
                let mut revision__ = None;
                let mut surface_id__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Messages => {
                            if messages__.is_some() {
                                return Err(serde::de::Error::duplicate_field("messages"));
                            }
                            messages__ = map_.next_value()?;
                        }
                        GeneratedField::Revision => {
                            if revision__.is_some() {
                                return Err(serde::de::Error::duplicate_field("revision"));
                            }
                            revision__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::SurfaceId => {
                            if surface_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("surfaceId"));
                            }
                            surface_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(A2uiCard {
                    messages: messages__,
                    revision: revision__.unwrap_or_default(),
                    surface_id: surface_id__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.sharkfin.v1.A2UICard", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for A2uiCardAction {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.action_id != 0 {
            len += 1;
        }
        if self.message_id != 0 {
            len += 1;
        }
        if !self.name.is_empty() {
            len += 1;
        }
        if self.revision != 0 {
            len += 1;
        }
        if self.seq != 0 {
            len += 1;
        }
        if !self.text.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.sharkfin.v1.A2UICardAction", len)?;
        if self.action_id != 0 {
            struct_ser.serialize_field("action_id", &self.action_id)?;
        }
        if self.message_id != 0 {
            struct_ser.serialize_field("message_id", &self.message_id)?;
        }
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if self.revision != 0 {
            struct_ser.serialize_field("revision", &self.revision)?;
        }
        if self.seq != 0 {
            struct_ser.serialize_field("seq", &self.seq)?;
        }
        if !self.text.is_empty() {
            struct_ser.serialize_field("text", &self.text)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for A2uiCardAction {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "action_id",
            "actionId",
            "message_id",
            "messageId",
            "name",
            "revision",
            "seq",
            "text",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            ActionId,
            MessageId,
            Name,
            Revision,
            Seq,
            Text,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "actionId" | "action_id" => Ok(GeneratedField::ActionId),
                            "messageId" | "message_id" => Ok(GeneratedField::MessageId),
                            "name" => Ok(GeneratedField::Name),
                            "revision" => Ok(GeneratedField::Revision),
                            "seq" => Ok(GeneratedField::Seq),
                            "text" => Ok(GeneratedField::Text),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = A2uiCardAction;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.sharkfin.v1.A2UICardAction")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<A2uiCardAction, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut action_id__ = None;
                let mut message_id__ = None;
                let mut name__ = None;
                let mut revision__ = None;
                let mut seq__ = None;
                let mut text__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::ActionId => {
                            if action_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("actionId"));
                            }
                            action_id__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::MessageId => {
                            if message_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("messageId"));
                            }
                            message_id__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Revision => {
                            if revision__.is_some() {
                                return Err(serde::de::Error::duplicate_field("revision"));
                            }
                            revision__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Seq => {
                            if seq__.is_some() {
                                return Err(serde::de::Error::duplicate_field("seq"));
                            }
                            seq__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Text => {
                            if text__.is_some() {
                                return Err(serde::de::Error::duplicate_field("text"));
                            }
                            text__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(A2uiCardAction {
                    action_id: action_id__.unwrap_or_default(),
                    message_id: message_id__.unwrap_or_default(),
                    name: name__.unwrap_or_default(),
                    revision: revision__.unwrap_or_default(),
                    seq: seq__.unwrap_or_default(),
                    text: text__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.sharkfin.v1.A2UICardAction", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for A2uiResponded {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.meta.is_some() {
            len += 1;
        }
        if !self.channel.is_empty() {
            len += 1;
        }
        if !self.channel_uuid.is_empty() {
            len += 1;
        }
        if !self.channel_type.is_empty() {
            len += 1;
        }
        if self.channel_public {
            len += 1;
        }
        if !self.message_id.is_empty() {
            len += 1;
        }
        if self.seq != 0 {
            len += 1;
        }
        if self.responder.is_some() {
            len += 1;
        }
        if !self.choices.is_empty() {
            len += 1;
        }
        if self.other_text.is_some() {
            len += 1;
        }
        if !self.summary.is_empty() {
            len += 1;
        }
        if self.reply_message_id.is_some() {
            len += 1;
        }
        if self.reply_seq.is_some() {
            len += 1;
        }
        if self.responded_at.is_some() {
            len += 1;
        }
        if self.a2ui_surfaces.is_some() {
            len += 1;
        }
        if self.metadata.is_some() {
            len += 1;
        }
        if self.source.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.sharkfin.v1.A2UIResponded", len)?;
        if let Some(v) = self.meta.as_ref() {
            struct_ser.serialize_field("meta", v)?;
        }
        if !self.channel.is_empty() {
            struct_ser.serialize_field("channel", &self.channel)?;
        }
        if !self.channel_uuid.is_empty() {
            struct_ser.serialize_field("channel_uuid", &self.channel_uuid)?;
        }
        if !self.channel_type.is_empty() {
            struct_ser.serialize_field("channel_type", &self.channel_type)?;
        }
        if self.channel_public {
            struct_ser.serialize_field("channel_public", &self.channel_public)?;
        }
        if !self.message_id.is_empty() {
            struct_ser.serialize_field("message_id", &self.message_id)?;
        }
        if self.seq != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("seq", ToString::to_string(&self.seq).as_str())?;
        }
        if let Some(v) = self.responder.as_ref() {
            struct_ser.serialize_field("responder", v)?;
        }
        if !self.choices.is_empty() {
            struct_ser.serialize_field("choices", &self.choices)?;
        }
        if let Some(v) = self.other_text.as_ref() {
            struct_ser.serialize_field("other_text", v)?;
        }
        if !self.summary.is_empty() {
            struct_ser.serialize_field("summary", &self.summary)?;
        }
        if let Some(v) = self.reply_message_id.as_ref() {
            struct_ser.serialize_field("reply_message_id", v)?;
        }
        if let Some(v) = self.reply_seq.as_ref() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("reply_seq", ToString::to_string(&v).as_str())?;
        }
        if let Some(v) = self.responded_at.as_ref() {
            struct_ser.serialize_field("responded_at", v)?;
        }
        if let Some(v) = self.a2ui_surfaces.as_ref() {
            struct_ser.serialize_field("a2ui_surfaces", v)?;
        }
        if let Some(v) = self.metadata.as_ref() {
            struct_ser.serialize_field("metadata", v)?;
        }
        if let Some(v) = self.source.as_ref() {
            struct_ser.serialize_field("source", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for A2uiResponded {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "meta",
            "channel",
            "channel_uuid",
            "channelUuid",
            "channel_type",
            "channelType",
            "channel_public",
            "channelPublic",
            "message_id",
            "messageId",
            "seq",
            "responder",
            "choices",
            "other_text",
            "otherText",
            "summary",
            "reply_message_id",
            "replyMessageId",
            "reply_seq",
            "replySeq",
            "responded_at",
            "respondedAt",
            "a2ui_surfaces",
            "a2uiSurfaces",
            "metadata",
            "source",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Meta,
            Channel,
            ChannelUuid,
            ChannelType,
            ChannelPublic,
            MessageId,
            Seq,
            Responder,
            Choices,
            OtherText,
            Summary,
            ReplyMessageId,
            ReplySeq,
            RespondedAt,
            A2uiSurfaces,
            Metadata,
            Source,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "meta" => Ok(GeneratedField::Meta),
                            "channel" => Ok(GeneratedField::Channel),
                            "channelUuid" | "channel_uuid" => Ok(GeneratedField::ChannelUuid),
                            "channelType" | "channel_type" => Ok(GeneratedField::ChannelType),
                            "channelPublic" | "channel_public" => Ok(GeneratedField::ChannelPublic),
                            "messageId" | "message_id" => Ok(GeneratedField::MessageId),
                            "seq" => Ok(GeneratedField::Seq),
                            "responder" => Ok(GeneratedField::Responder),
                            "choices" => Ok(GeneratedField::Choices),
                            "otherText" | "other_text" => Ok(GeneratedField::OtherText),
                            "summary" => Ok(GeneratedField::Summary),
                            "replyMessageId" | "reply_message_id" => Ok(GeneratedField::ReplyMessageId),
                            "replySeq" | "reply_seq" => Ok(GeneratedField::ReplySeq),
                            "respondedAt" | "responded_at" => Ok(GeneratedField::RespondedAt),
                            "a2uiSurfaces" | "a2ui_surfaces" => Ok(GeneratedField::A2uiSurfaces),
                            "metadata" => Ok(GeneratedField::Metadata),
                            "source" => Ok(GeneratedField::Source),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = A2uiResponded;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.sharkfin.v1.A2UIResponded")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<A2uiResponded, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut meta__ = None;
                let mut channel__ = None;
                let mut channel_uuid__ = None;
                let mut channel_type__ = None;
                let mut channel_public__ = None;
                let mut message_id__ = None;
                let mut seq__ = None;
                let mut responder__ = None;
                let mut choices__ = None;
                let mut other_text__ = None;
                let mut summary__ = None;
                let mut reply_message_id__ = None;
                let mut reply_seq__ = None;
                let mut responded_at__ = None;
                let mut a2ui_surfaces__ = None;
                let mut metadata__ = None;
                let mut source__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Meta => {
                            if meta__.is_some() {
                                return Err(serde::de::Error::duplicate_field("meta"));
                            }
                            meta__ = map_.next_value()?;
                        }
                        GeneratedField::Channel => {
                            if channel__.is_some() {
                                return Err(serde::de::Error::duplicate_field("channel"));
                            }
                            channel__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ChannelUuid => {
                            if channel_uuid__.is_some() {
                                return Err(serde::de::Error::duplicate_field("channelUuid"));
                            }
                            channel_uuid__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ChannelType => {
                            if channel_type__.is_some() {
                                return Err(serde::de::Error::duplicate_field("channelType"));
                            }
                            channel_type__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ChannelPublic => {
                            if channel_public__.is_some() {
                                return Err(serde::de::Error::duplicate_field("channelPublic"));
                            }
                            channel_public__ = Some(map_.next_value()?);
                        }
                        GeneratedField::MessageId => {
                            if message_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("messageId"));
                            }
                            message_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Seq => {
                            if seq__.is_some() {
                                return Err(serde::de::Error::duplicate_field("seq"));
                            }
                            seq__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Responder => {
                            if responder__.is_some() {
                                return Err(serde::de::Error::duplicate_field("responder"));
                            }
                            responder__ = map_.next_value()?;
                        }
                        GeneratedField::Choices => {
                            if choices__.is_some() {
                                return Err(serde::de::Error::duplicate_field("choices"));
                            }
                            choices__ = Some(map_.next_value()?);
                        }
                        GeneratedField::OtherText => {
                            if other_text__.is_some() {
                                return Err(serde::de::Error::duplicate_field("otherText"));
                            }
                            other_text__ = map_.next_value()?;
                        }
                        GeneratedField::Summary => {
                            if summary__.is_some() {
                                return Err(serde::de::Error::duplicate_field("summary"));
                            }
                            summary__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ReplyMessageId => {
                            if reply_message_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("replyMessageId"));
                            }
                            reply_message_id__ = map_.next_value()?;
                        }
                        GeneratedField::ReplySeq => {
                            if reply_seq__.is_some() {
                                return Err(serde::de::Error::duplicate_field("replySeq"));
                            }
                            reply_seq__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::RespondedAt => {
                            if responded_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("respondedAt"));
                            }
                            responded_at__ = map_.next_value()?;
                        }
                        GeneratedField::A2uiSurfaces => {
                            if a2ui_surfaces__.is_some() {
                                return Err(serde::de::Error::duplicate_field("a2uiSurfaces"));
                            }
                            a2ui_surfaces__ = map_.next_value()?;
                        }
                        GeneratedField::Metadata => {
                            if metadata__.is_some() {
                                return Err(serde::de::Error::duplicate_field("metadata"));
                            }
                            metadata__ = map_.next_value()?;
                        }
                        GeneratedField::Source => {
                            if source__.is_some() {
                                return Err(serde::de::Error::duplicate_field("source"));
                            }
                            source__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(A2uiResponded {
                    meta: meta__,
                    channel: channel__.unwrap_or_default(),
                    channel_uuid: channel_uuid__.unwrap_or_default(),
                    channel_type: channel_type__.unwrap_or_default(),
                    channel_public: channel_public__.unwrap_or_default(),
                    message_id: message_id__.unwrap_or_default(),
                    seq: seq__.unwrap_or_default(),
                    responder: responder__,
                    choices: choices__.unwrap_or_default(),
                    other_text: other_text__,
                    summary: summary__.unwrap_or_default(),
                    reply_message_id: reply_message_id__,
                    reply_seq: reply_seq__,
                    responded_at: responded_at__,
                    a2ui_surfaces: a2ui_surfaces__,
                    metadata: metadata__,
                    source: source__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.sharkfin.v1.A2UIResponded", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for AddReactionRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.emoji.is_empty() {
            len += 1;
        }
        if self.toggle {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.sharkfin.v1.AddReactionRequest", len)?;
        if !self.emoji.is_empty() {
            struct_ser.serialize_field("emoji", &self.emoji)?;
        }
        if self.toggle {
            struct_ser.serialize_field("toggle", &self.toggle)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for AddReactionRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "emoji",
            "toggle",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Emoji,
            Toggle,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "emoji" => Ok(GeneratedField::Emoji),
                            "toggle" => Ok(GeneratedField::Toggle),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = AddReactionRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.sharkfin.v1.AddReactionRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<AddReactionRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut emoji__ = None;
                let mut toggle__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Emoji => {
                            if emoji__.is_some() {
                                return Err(serde::de::Error::duplicate_field("emoji"));
                            }
                            emoji__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Toggle => {
                            if toggle__.is_some() {
                                return Err(serde::de::Error::duplicate_field("toggle"));
                            }
                            toggle__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(AddReactionRequest {
                    emoji: emoji__.unwrap_or_default(),
                    toggle: toggle__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.sharkfin.v1.AddReactionRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for AddReactionResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.message_id != 0 {
            len += 1;
        }
        if self.seq != 0 {
            len += 1;
        }
        if !self.channel.is_empty() {
            len += 1;
        }
        if !self.channel_uuid.is_empty() {
            len += 1;
        }
        if !self.emoji.is_empty() {
            len += 1;
        }
        if self.added {
            len += 1;
        }
        if self.changed {
            len += 1;
        }
        if !self.reactions.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.sharkfin.v1.AddReactionResponse", len)?;
        if self.message_id != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("message_id", ToString::to_string(&self.message_id).as_str())?;
        }
        if self.seq != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("seq", ToString::to_string(&self.seq).as_str())?;
        }
        if !self.channel.is_empty() {
            struct_ser.serialize_field("channel", &self.channel)?;
        }
        if !self.channel_uuid.is_empty() {
            struct_ser.serialize_field("channel_uuid", &self.channel_uuid)?;
        }
        if !self.emoji.is_empty() {
            struct_ser.serialize_field("emoji", &self.emoji)?;
        }
        if self.added {
            struct_ser.serialize_field("added", &self.added)?;
        }
        if self.changed {
            struct_ser.serialize_field("changed", &self.changed)?;
        }
        if !self.reactions.is_empty() {
            struct_ser.serialize_field("reactions", &self.reactions)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for AddReactionResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "message_id",
            "messageId",
            "seq",
            "channel",
            "channel_uuid",
            "channelUuid",
            "emoji",
            "added",
            "changed",
            "reactions",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            MessageId,
            Seq,
            Channel,
            ChannelUuid,
            Emoji,
            Added,
            Changed,
            Reactions,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "messageId" | "message_id" => Ok(GeneratedField::MessageId),
                            "seq" => Ok(GeneratedField::Seq),
                            "channel" => Ok(GeneratedField::Channel),
                            "channelUuid" | "channel_uuid" => Ok(GeneratedField::ChannelUuid),
                            "emoji" => Ok(GeneratedField::Emoji),
                            "added" => Ok(GeneratedField::Added),
                            "changed" => Ok(GeneratedField::Changed),
                            "reactions" => Ok(GeneratedField::Reactions),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = AddReactionResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.sharkfin.v1.AddReactionResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<AddReactionResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut message_id__ = None;
                let mut seq__ = None;
                let mut channel__ = None;
                let mut channel_uuid__ = None;
                let mut emoji__ = None;
                let mut added__ = None;
                let mut changed__ = None;
                let mut reactions__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::MessageId => {
                            if message_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("messageId"));
                            }
                            message_id__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Seq => {
                            if seq__.is_some() {
                                return Err(serde::de::Error::duplicate_field("seq"));
                            }
                            seq__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Channel => {
                            if channel__.is_some() {
                                return Err(serde::de::Error::duplicate_field("channel"));
                            }
                            channel__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ChannelUuid => {
                            if channel_uuid__.is_some() {
                                return Err(serde::de::Error::duplicate_field("channelUuid"));
                            }
                            channel_uuid__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Emoji => {
                            if emoji__.is_some() {
                                return Err(serde::de::Error::duplicate_field("emoji"));
                            }
                            emoji__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Added => {
                            if added__.is_some() {
                                return Err(serde::de::Error::duplicate_field("added"));
                            }
                            added__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Changed => {
                            if changed__.is_some() {
                                return Err(serde::de::Error::duplicate_field("changed"));
                            }
                            changed__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Reactions => {
                            if reactions__.is_some() {
                                return Err(serde::de::Error::duplicate_field("reactions"));
                            }
                            reactions__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(AddReactionResponse {
                    message_id: message_id__.unwrap_or_default(),
                    seq: seq__.unwrap_or_default(),
                    channel: channel__.unwrap_or_default(),
                    channel_uuid: channel_uuid__.unwrap_or_default(),
                    emoji: emoji__.unwrap_or_default(),
                    added: added__.unwrap_or_default(),
                    changed: changed__.unwrap_or_default(),
                    reactions: reactions__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.sharkfin.v1.AddReactionResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for AskQuestionRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.question.is_empty() {
            len += 1;
        }
        if !self.options.is_empty() {
            len += 1;
        }
        if self.multi {
            len += 1;
        }
        if self.checklist {
            len += 1;
        }
        if self.other {
            len += 1;
        }
        if !self.other_label.is_empty() {
            len += 1;
        }
        if !self.r#for.is_empty() {
            len += 1;
        }
        if !self.attachment_ids.is_empty() {
            len += 1;
        }
        if !self.media.is_empty() {
            len += 1;
        }
        if self.sender_metadata.is_some() {
            len += 1;
        }
        if !self.reply_to.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.sharkfin.v1.AskQuestionRequest", len)?;
        if !self.question.is_empty() {
            struct_ser.serialize_field("question", &self.question)?;
        }
        if !self.options.is_empty() {
            struct_ser.serialize_field("options", &self.options)?;
        }
        if self.multi {
            struct_ser.serialize_field("multi", &self.multi)?;
        }
        if self.checklist {
            struct_ser.serialize_field("checklist", &self.checklist)?;
        }
        if self.other {
            struct_ser.serialize_field("other", &self.other)?;
        }
        if !self.other_label.is_empty() {
            struct_ser.serialize_field("other_label", &self.other_label)?;
        }
        if !self.r#for.is_empty() {
            struct_ser.serialize_field("for", &self.r#for)?;
        }
        if !self.attachment_ids.is_empty() {
            struct_ser.serialize_field("attachment_ids", &self.attachment_ids)?;
        }
        if !self.media.is_empty() {
            struct_ser.serialize_field("media", &self.media)?;
        }
        if let Some(v) = self.sender_metadata.as_ref() {
            struct_ser.serialize_field("sender_metadata", v)?;
        }
        if !self.reply_to.is_empty() {
            struct_ser.serialize_field("reply_to", &self.reply_to)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for AskQuestionRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "question",
            "options",
            "multi",
            "checklist",
            "other",
            "other_label",
            "otherLabel",
            "for",
            "attachment_ids",
            "attachmentIds",
            "media",
            "sender_metadata",
            "senderMetadata",
            "reply_to",
            "replyTo",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Question,
            Options,
            Multi,
            Checklist,
            Other,
            OtherLabel,
            For,
            AttachmentIds,
            Media,
            SenderMetadata,
            ReplyTo,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "question" => Ok(GeneratedField::Question),
                            "options" => Ok(GeneratedField::Options),
                            "multi" => Ok(GeneratedField::Multi),
                            "checklist" => Ok(GeneratedField::Checklist),
                            "other" => Ok(GeneratedField::Other),
                            "otherLabel" | "other_label" => Ok(GeneratedField::OtherLabel),
                            "for" => Ok(GeneratedField::For),
                            "attachmentIds" | "attachment_ids" => Ok(GeneratedField::AttachmentIds),
                            "media" => Ok(GeneratedField::Media),
                            "senderMetadata" | "sender_metadata" => Ok(GeneratedField::SenderMetadata),
                            "replyTo" | "reply_to" => Ok(GeneratedField::ReplyTo),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = AskQuestionRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.sharkfin.v1.AskQuestionRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<AskQuestionRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut question__ = None;
                let mut options__ = None;
                let mut multi__ = None;
                let mut checklist__ = None;
                let mut other__ = None;
                let mut other_label__ = None;
                let mut r#for__ = None;
                let mut attachment_ids__ = None;
                let mut media__ = None;
                let mut sender_metadata__ = None;
                let mut reply_to__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Question => {
                            if question__.is_some() {
                                return Err(serde::de::Error::duplicate_field("question"));
                            }
                            question__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Options => {
                            if options__.is_some() {
                                return Err(serde::de::Error::duplicate_field("options"));
                            }
                            options__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Multi => {
                            if multi__.is_some() {
                                return Err(serde::de::Error::duplicate_field("multi"));
                            }
                            multi__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Checklist => {
                            if checklist__.is_some() {
                                return Err(serde::de::Error::duplicate_field("checklist"));
                            }
                            checklist__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Other => {
                            if other__.is_some() {
                                return Err(serde::de::Error::duplicate_field("other"));
                            }
                            other__ = Some(map_.next_value()?);
                        }
                        GeneratedField::OtherLabel => {
                            if other_label__.is_some() {
                                return Err(serde::de::Error::duplicate_field("otherLabel"));
                            }
                            other_label__ = Some(map_.next_value()?);
                        }
                        GeneratedField::For => {
                            if r#for__.is_some() {
                                return Err(serde::de::Error::duplicate_field("for"));
                            }
                            r#for__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AttachmentIds => {
                            if attachment_ids__.is_some() {
                                return Err(serde::de::Error::duplicate_field("attachmentIds"));
                            }
                            attachment_ids__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Media => {
                            if media__.is_some() {
                                return Err(serde::de::Error::duplicate_field("media"));
                            }
                            media__ = Some(map_.next_value()?);
                        }
                        GeneratedField::SenderMetadata => {
                            if sender_metadata__.is_some() {
                                return Err(serde::de::Error::duplicate_field("senderMetadata"));
                            }
                            sender_metadata__ = map_.next_value()?;
                        }
                        GeneratedField::ReplyTo => {
                            if reply_to__.is_some() {
                                return Err(serde::de::Error::duplicate_field("replyTo"));
                            }
                            reply_to__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(AskQuestionRequest {
                    question: question__.unwrap_or_default(),
                    options: options__.unwrap_or_default(),
                    multi: multi__.unwrap_or_default(),
                    checklist: checklist__.unwrap_or_default(),
                    other: other__.unwrap_or_default(),
                    other_label: other_label__.unwrap_or_default(),
                    r#for: r#for__.unwrap_or_default(),
                    attachment_ids: attachment_ids__.unwrap_or_default(),
                    media: media__.unwrap_or_default(),
                    sender_metadata: sender_metadata__,
                    reply_to: reply_to__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.sharkfin.v1.AskQuestionRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for AskQuestionResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.id != 0 {
            len += 1;
        }
        if self.seq != 0 {
            len += 1;
        }
        if !self.channel.is_empty() {
            len += 1;
        }
        if !self.channel_uuid.is_empty() {
            len += 1;
        }
        if !self.body.is_empty() {
            len += 1;
        }
        if self.prompt.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.sharkfin.v1.AskQuestionResponse", len)?;
        if self.id != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("id", ToString::to_string(&self.id).as_str())?;
        }
        if self.seq != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("seq", ToString::to_string(&self.seq).as_str())?;
        }
        if !self.channel.is_empty() {
            struct_ser.serialize_field("channel", &self.channel)?;
        }
        if !self.channel_uuid.is_empty() {
            struct_ser.serialize_field("channel_uuid", &self.channel_uuid)?;
        }
        if !self.body.is_empty() {
            struct_ser.serialize_field("body", &self.body)?;
        }
        if let Some(v) = self.prompt.as_ref() {
            struct_ser.serialize_field("prompt", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for AskQuestionResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "seq",
            "channel",
            "channel_uuid",
            "channelUuid",
            "body",
            "prompt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            Seq,
            Channel,
            ChannelUuid,
            Body,
            Prompt,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "id" => Ok(GeneratedField::Id),
                            "seq" => Ok(GeneratedField::Seq),
                            "channel" => Ok(GeneratedField::Channel),
                            "channelUuid" | "channel_uuid" => Ok(GeneratedField::ChannelUuid),
                            "body" => Ok(GeneratedField::Body),
                            "prompt" => Ok(GeneratedField::Prompt),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = AskQuestionResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.sharkfin.v1.AskQuestionResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<AskQuestionResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut seq__ = None;
                let mut channel__ = None;
                let mut channel_uuid__ = None;
                let mut body__ = None;
                let mut prompt__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Seq => {
                            if seq__.is_some() {
                                return Err(serde::de::Error::duplicate_field("seq"));
                            }
                            seq__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Channel => {
                            if channel__.is_some() {
                                return Err(serde::de::Error::duplicate_field("channel"));
                            }
                            channel__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ChannelUuid => {
                            if channel_uuid__.is_some() {
                                return Err(serde::de::Error::duplicate_field("channelUuid"));
                            }
                            channel_uuid__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Body => {
                            if body__.is_some() {
                                return Err(serde::de::Error::duplicate_field("body"));
                            }
                            body__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Prompt => {
                            if prompt__.is_some() {
                                return Err(serde::de::Error::duplicate_field("prompt"));
                            }
                            prompt__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(AskQuestionResponse {
                    id: id__.unwrap_or_default(),
                    seq: seq__.unwrap_or_default(),
                    channel: channel__.unwrap_or_default(),
                    channel_uuid: channel_uuid__.unwrap_or_default(),
                    body: body__.unwrap_or_default(),
                    prompt: prompt__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.sharkfin.v1.AskQuestionResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for Attachment {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.id.is_empty() {
            len += 1;
        }
        if !self.filename.is_empty() {
            len += 1;
        }
        if !self.content_type.is_empty() {
            len += 1;
        }
        if self.size_bytes != 0 {
            len += 1;
        }
        if self.width.is_some() {
            len += 1;
        }
        if self.height.is_some() {
            len += 1;
        }
        if self.duration_ms.is_some() {
            len += 1;
        }
        if self.inline {
            len += 1;
        }
        if !self.url.is_empty() {
            len += 1;
        }
        if !self.url_expires_at.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.sharkfin.v1.Attachment", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.filename.is_empty() {
            struct_ser.serialize_field("filename", &self.filename)?;
        }
        if !self.content_type.is_empty() {
            struct_ser.serialize_field("content_type", &self.content_type)?;
        }
        if self.size_bytes != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("size_bytes", ToString::to_string(&self.size_bytes).as_str())?;
        }
        if let Some(v) = self.width.as_ref() {
            struct_ser.serialize_field("width", v)?;
        }
        if let Some(v) = self.height.as_ref() {
            struct_ser.serialize_field("height", v)?;
        }
        if let Some(v) = self.duration_ms.as_ref() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("duration_ms", ToString::to_string(&v).as_str())?;
        }
        if self.inline {
            struct_ser.serialize_field("inline", &self.inline)?;
        }
        if !self.url.is_empty() {
            struct_ser.serialize_field("url", &self.url)?;
        }
        if !self.url_expires_at.is_empty() {
            struct_ser.serialize_field("url_expires_at", &self.url_expires_at)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for Attachment {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "filename",
            "content_type",
            "contentType",
            "size_bytes",
            "sizeBytes",
            "width",
            "height",
            "duration_ms",
            "durationMs",
            "inline",
            "url",
            "url_expires_at",
            "urlExpiresAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            Filename,
            ContentType,
            SizeBytes,
            Width,
            Height,
            DurationMs,
            Inline,
            Url,
            UrlExpiresAt,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "id" => Ok(GeneratedField::Id),
                            "filename" => Ok(GeneratedField::Filename),
                            "contentType" | "content_type" => Ok(GeneratedField::ContentType),
                            "sizeBytes" | "size_bytes" => Ok(GeneratedField::SizeBytes),
                            "width" => Ok(GeneratedField::Width),
                            "height" => Ok(GeneratedField::Height),
                            "durationMs" | "duration_ms" => Ok(GeneratedField::DurationMs),
                            "inline" => Ok(GeneratedField::Inline),
                            "url" => Ok(GeneratedField::Url),
                            "urlExpiresAt" | "url_expires_at" => Ok(GeneratedField::UrlExpiresAt),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = Attachment;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.sharkfin.v1.Attachment")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<Attachment, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut filename__ = None;
                let mut content_type__ = None;
                let mut size_bytes__ = None;
                let mut width__ = None;
                let mut height__ = None;
                let mut duration_ms__ = None;
                let mut inline__ = None;
                let mut url__ = None;
                let mut url_expires_at__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Filename => {
                            if filename__.is_some() {
                                return Err(serde::de::Error::duplicate_field("filename"));
                            }
                            filename__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ContentType => {
                            if content_type__.is_some() {
                                return Err(serde::de::Error::duplicate_field("contentType"));
                            }
                            content_type__ = Some(map_.next_value()?);
                        }
                        GeneratedField::SizeBytes => {
                            if size_bytes__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sizeBytes"));
                            }
                            size_bytes__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Width => {
                            if width__.is_some() {
                                return Err(serde::de::Error::duplicate_field("width"));
                            }
                            width__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::Height => {
                            if height__.is_some() {
                                return Err(serde::de::Error::duplicate_field("height"));
                            }
                            height__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::DurationMs => {
                            if duration_ms__.is_some() {
                                return Err(serde::de::Error::duplicate_field("durationMs"));
                            }
                            duration_ms__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::Inline => {
                            if inline__.is_some() {
                                return Err(serde::de::Error::duplicate_field("inline"));
                            }
                            inline__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Url => {
                            if url__.is_some() {
                                return Err(serde::de::Error::duplicate_field("url"));
                            }
                            url__ = Some(map_.next_value()?);
                        }
                        GeneratedField::UrlExpiresAt => {
                            if url_expires_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("urlExpiresAt"));
                            }
                            url_expires_at__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(Attachment {
                    id: id__.unwrap_or_default(),
                    filename: filename__.unwrap_or_default(),
                    content_type: content_type__.unwrap_or_default(),
                    size_bytes: size_bytes__.unwrap_or_default(),
                    width: width__,
                    height: height__,
                    duration_ms: duration_ms__,
                    inline: inline__.unwrap_or_default(),
                    url: url__.unwrap_or_default(),
                    url_expires_at: url_expires_at__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.sharkfin.v1.Attachment", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for AttachmentBrief {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.id.is_empty() {
            len += 1;
        }
        if !self.filename.is_empty() {
            len += 1;
        }
        if !self.content_type.is_empty() {
            len += 1;
        }
        if self.size_bytes != 0 {
            len += 1;
        }
        if self.width.is_some() {
            len += 1;
        }
        if self.height.is_some() {
            len += 1;
        }
        if self.duration_ms.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.sharkfin.v1.AttachmentBrief", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.filename.is_empty() {
            struct_ser.serialize_field("filename", &self.filename)?;
        }
        if !self.content_type.is_empty() {
            struct_ser.serialize_field("content_type", &self.content_type)?;
        }
        if self.size_bytes != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("size_bytes", ToString::to_string(&self.size_bytes).as_str())?;
        }
        if let Some(v) = self.width.as_ref() {
            struct_ser.serialize_field("width", v)?;
        }
        if let Some(v) = self.height.as_ref() {
            struct_ser.serialize_field("height", v)?;
        }
        if let Some(v) = self.duration_ms.as_ref() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("duration_ms", ToString::to_string(&v).as_str())?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for AttachmentBrief {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "filename",
            "content_type",
            "contentType",
            "size_bytes",
            "sizeBytes",
            "width",
            "height",
            "duration_ms",
            "durationMs",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            Filename,
            ContentType,
            SizeBytes,
            Width,
            Height,
            DurationMs,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "id" => Ok(GeneratedField::Id),
                            "filename" => Ok(GeneratedField::Filename),
                            "contentType" | "content_type" => Ok(GeneratedField::ContentType),
                            "sizeBytes" | "size_bytes" => Ok(GeneratedField::SizeBytes),
                            "width" => Ok(GeneratedField::Width),
                            "height" => Ok(GeneratedField::Height),
                            "durationMs" | "duration_ms" => Ok(GeneratedField::DurationMs),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = AttachmentBrief;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.sharkfin.v1.AttachmentBrief")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<AttachmentBrief, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut filename__ = None;
                let mut content_type__ = None;
                let mut size_bytes__ = None;
                let mut width__ = None;
                let mut height__ = None;
                let mut duration_ms__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Filename => {
                            if filename__.is_some() {
                                return Err(serde::de::Error::duplicate_field("filename"));
                            }
                            filename__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ContentType => {
                            if content_type__.is_some() {
                                return Err(serde::de::Error::duplicate_field("contentType"));
                            }
                            content_type__ = Some(map_.next_value()?);
                        }
                        GeneratedField::SizeBytes => {
                            if size_bytes__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sizeBytes"));
                            }
                            size_bytes__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Width => {
                            if width__.is_some() {
                                return Err(serde::de::Error::duplicate_field("width"));
                            }
                            width__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::Height => {
                            if height__.is_some() {
                                return Err(serde::de::Error::duplicate_field("height"));
                            }
                            height__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::DurationMs => {
                            if duration_ms__.is_some() {
                                return Err(serde::de::Error::duplicate_field("durationMs"));
                            }
                            duration_ms__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(AttachmentBrief {
                    id: id__.unwrap_or_default(),
                    filename: filename__.unwrap_or_default(),
                    content_type: content_type__.unwrap_or_default(),
                    size_bytes: size_bytes__.unwrap_or_default(),
                    width: width__,
                    height: height__,
                    duration_ms: duration_ms__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.sharkfin.v1.AttachmentBrief", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for AttachmentUrl {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.url.is_empty() {
            len += 1;
        }
        if !self.url_expires_at.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.sharkfin.v1.AttachmentUrl", len)?;
        if !self.url.is_empty() {
            struct_ser.serialize_field("url", &self.url)?;
        }
        if !self.url_expires_at.is_empty() {
            struct_ser.serialize_field("url_expires_at", &self.url_expires_at)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for AttachmentUrl {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "url",
            "url_expires_at",
            "urlExpiresAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Url,
            UrlExpiresAt,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "url" => Ok(GeneratedField::Url),
                            "urlExpiresAt" | "url_expires_at" => Ok(GeneratedField::UrlExpiresAt),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = AttachmentUrl;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.sharkfin.v1.AttachmentUrl")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<AttachmentUrl, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut url__ = None;
                let mut url_expires_at__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Url => {
                            if url__.is_some() {
                                return Err(serde::de::Error::duplicate_field("url"));
                            }
                            url__ = Some(map_.next_value()?);
                        }
                        GeneratedField::UrlExpiresAt => {
                            if url_expires_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("urlExpiresAt"));
                            }
                            url_expires_at__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(AttachmentUrl {
                    url: url__.unwrap_or_default(),
                    url_expires_at: url_expires_at__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.sharkfin.v1.AttachmentUrl", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CardUpdated {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.card.is_some() {
            len += 1;
        }
        if !self.channel.is_empty() {
            len += 1;
        }
        if !self.channel_type.is_empty() {
            len += 1;
        }
        if !self.channel_uuid.is_empty() {
            len += 1;
        }
        if self.closed {
            len += 1;
        }
        if self.message_id != 0 {
            len += 1;
        }
        if self.revision != 0 {
            len += 1;
        }
        if self.seq != 0 {
            len += 1;
        }
        if !self.updated_at.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.sharkfin.v1.CardUpdated", len)?;
        if let Some(v) = self.card.as_ref() {
            struct_ser.serialize_field("card", v)?;
        }
        if !self.channel.is_empty() {
            struct_ser.serialize_field("channel", &self.channel)?;
        }
        if !self.channel_type.is_empty() {
            struct_ser.serialize_field("channel_type", &self.channel_type)?;
        }
        if !self.channel_uuid.is_empty() {
            struct_ser.serialize_field("channel_uuid", &self.channel_uuid)?;
        }
        if self.closed {
            struct_ser.serialize_field("closed", &self.closed)?;
        }
        if self.message_id != 0 {
            struct_ser.serialize_field("message_id", &self.message_id)?;
        }
        if self.revision != 0 {
            struct_ser.serialize_field("revision", &self.revision)?;
        }
        if self.seq != 0 {
            struct_ser.serialize_field("seq", &self.seq)?;
        }
        if !self.updated_at.is_empty() {
            struct_ser.serialize_field("updated_at", &self.updated_at)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CardUpdated {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "card",
            "channel",
            "channel_type",
            "channelType",
            "channel_uuid",
            "channelUuid",
            "closed",
            "message_id",
            "messageId",
            "revision",
            "seq",
            "updated_at",
            "updatedAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Card,
            Channel,
            ChannelType,
            ChannelUuid,
            Closed,
            MessageId,
            Revision,
            Seq,
            UpdatedAt,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "card" => Ok(GeneratedField::Card),
                            "channel" => Ok(GeneratedField::Channel),
                            "channelType" | "channel_type" => Ok(GeneratedField::ChannelType),
                            "channelUuid" | "channel_uuid" => Ok(GeneratedField::ChannelUuid),
                            "closed" => Ok(GeneratedField::Closed),
                            "messageId" | "message_id" => Ok(GeneratedField::MessageId),
                            "revision" => Ok(GeneratedField::Revision),
                            "seq" => Ok(GeneratedField::Seq),
                            "updatedAt" | "updated_at" => Ok(GeneratedField::UpdatedAt),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CardUpdated;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.sharkfin.v1.CardUpdated")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CardUpdated, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut card__ = None;
                let mut channel__ = None;
                let mut channel_type__ = None;
                let mut channel_uuid__ = None;
                let mut closed__ = None;
                let mut message_id__ = None;
                let mut revision__ = None;
                let mut seq__ = None;
                let mut updated_at__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Card => {
                            if card__.is_some() {
                                return Err(serde::de::Error::duplicate_field("card"));
                            }
                            card__ = map_.next_value()?;
                        }
                        GeneratedField::Channel => {
                            if channel__.is_some() {
                                return Err(serde::de::Error::duplicate_field("channel"));
                            }
                            channel__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ChannelType => {
                            if channel_type__.is_some() {
                                return Err(serde::de::Error::duplicate_field("channelType"));
                            }
                            channel_type__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ChannelUuid => {
                            if channel_uuid__.is_some() {
                                return Err(serde::de::Error::duplicate_field("channelUuid"));
                            }
                            channel_uuid__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Closed => {
                            if closed__.is_some() {
                                return Err(serde::de::Error::duplicate_field("closed"));
                            }
                            closed__ = Some(map_.next_value()?);
                        }
                        GeneratedField::MessageId => {
                            if message_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("messageId"));
                            }
                            message_id__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Revision => {
                            if revision__.is_some() {
                                return Err(serde::de::Error::duplicate_field("revision"));
                            }
                            revision__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Seq => {
                            if seq__.is_some() {
                                return Err(serde::de::Error::duplicate_field("seq"));
                            }
                            seq__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::UpdatedAt => {
                            if updated_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("updatedAt"));
                            }
                            updated_at__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CardUpdated {
                    card: card__,
                    channel: channel__.unwrap_or_default(),
                    channel_type: channel_type__.unwrap_or_default(),
                    channel_uuid: channel_uuid__.unwrap_or_default(),
                    closed: closed__.unwrap_or_default(),
                    message_id: message_id__.unwrap_or_default(),
                    revision: revision__.unwrap_or_default(),
                    seq: seq__.unwrap_or_default(),
                    updated_at: updated_at__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.sharkfin.v1.CardUpdated", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ChannelTeam {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.id.is_empty() {
            len += 1;
        }
        if !self.slug.is_empty() {
            len += 1;
        }
        if !self.name.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.sharkfin.v1.ChannelTeam", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.slug.is_empty() {
            struct_ser.serialize_field("slug", &self.slug)?;
        }
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ChannelTeam {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "slug",
            "name",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            Slug,
            Name,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "id" => Ok(GeneratedField::Id),
                            "slug" => Ok(GeneratedField::Slug),
                            "name" => Ok(GeneratedField::Name),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ChannelTeam;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.sharkfin.v1.ChannelTeam")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ChannelTeam, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut slug__ = None;
                let mut name__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Slug => {
                            if slug__.is_some() {
                                return Err(serde::de::Error::duplicate_field("slug"));
                            }
                            slug__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ChannelTeam {
                    id: id__.unwrap_or_default(),
                    slug: slug__.unwrap_or_default(),
                    name: name__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.sharkfin.v1.ChannelTeam", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ChannelUpdated {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.uuid.is_empty() {
            len += 1;
        }
        if !self.name.is_empty() {
            len += 1;
        }
        if self.public.is_some() {
            len += 1;
        }
        if self.team.is_some() {
            len += 1;
        }
        if self.default.is_some() {
            len += 1;
        }
        if !self.display_name.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.sharkfin.v1.ChannelUpdated", len)?;
        if !self.uuid.is_empty() {
            struct_ser.serialize_field("uuid", &self.uuid)?;
        }
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if let Some(v) = self.public.as_ref() {
            struct_ser.serialize_field("public", v)?;
        }
        if let Some(v) = self.team.as_ref() {
            struct_ser.serialize_field("team", v)?;
        }
        if let Some(v) = self.default.as_ref() {
            struct_ser.serialize_field("default", v)?;
        }
        if !self.display_name.is_empty() {
            struct_ser.serialize_field("display_name", &self.display_name)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ChannelUpdated {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "uuid",
            "name",
            "public",
            "team",
            "default",
            "display_name",
            "displayName",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Uuid,
            Name,
            Public,
            Team,
            Default,
            DisplayName,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "uuid" => Ok(GeneratedField::Uuid),
                            "name" => Ok(GeneratedField::Name),
                            "public" => Ok(GeneratedField::Public),
                            "team" => Ok(GeneratedField::Team),
                            "default" => Ok(GeneratedField::Default),
                            "displayName" | "display_name" => Ok(GeneratedField::DisplayName),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ChannelUpdated;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.sharkfin.v1.ChannelUpdated")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ChannelUpdated, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut uuid__ = None;
                let mut name__ = None;
                let mut public__ = None;
                let mut team__ = None;
                let mut default__ = None;
                let mut display_name__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Uuid => {
                            if uuid__.is_some() {
                                return Err(serde::de::Error::duplicate_field("uuid"));
                            }
                            uuid__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Public => {
                            if public__.is_some() {
                                return Err(serde::de::Error::duplicate_field("public"));
                            }
                            public__ = map_.next_value()?;
                        }
                        GeneratedField::Team => {
                            if team__.is_some() {
                                return Err(serde::de::Error::duplicate_field("team"));
                            }
                            team__ = map_.next_value()?;
                        }
                        GeneratedField::Default => {
                            if default__.is_some() {
                                return Err(serde::de::Error::duplicate_field("default"));
                            }
                            default__ = map_.next_value()?;
                        }
                        GeneratedField::DisplayName => {
                            if display_name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("displayName"));
                            }
                            display_name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ChannelUpdated {
                    uuid: uuid__.unwrap_or_default(),
                    name: name__.unwrap_or_default(),
                    public: public__,
                    team: team__,
                    default: default__,
                    display_name: display_name__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.sharkfin.v1.ChannelUpdated", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ClientCapabilities {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.permissions.is_empty() {
            len += 1;
        }
        if !self.teams.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.sharkfin.v1.ClientCapabilities", len)?;
        if !self.permissions.is_empty() {
            struct_ser.serialize_field("permissions", &self.permissions)?;
        }
        if !self.teams.is_empty() {
            struct_ser.serialize_field("teams", &self.teams)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ClientCapabilities {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "permissions",
            "teams",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Permissions,
            Teams,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "permissions" => Ok(GeneratedField::Permissions),
                            "teams" => Ok(GeneratedField::Teams),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ClientCapabilities;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.sharkfin.v1.ClientCapabilities")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ClientCapabilities, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut permissions__ = None;
                let mut teams__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Permissions => {
                            if permissions__.is_some() {
                                return Err(serde::de::Error::duplicate_field("permissions"));
                            }
                            permissions__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Teams => {
                            if teams__.is_some() {
                                return Err(serde::de::Error::duplicate_field("teams"));
                            }
                            teams__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ClientCapabilities {
                    permissions: permissions__.unwrap_or_default(),
                    teams: teams__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.sharkfin.v1.ClientCapabilities", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CreateAttachmentUrlsRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.ids.is_empty() {
            len += 1;
        }
        if !self.disposition.is_empty() {
            len += 1;
        }
        if self.proxy {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.sharkfin.v1.CreateAttachmentUrlsRequest", len)?;
        if !self.ids.is_empty() {
            struct_ser.serialize_field("ids", &self.ids)?;
        }
        if !self.disposition.is_empty() {
            struct_ser.serialize_field("disposition", &self.disposition)?;
        }
        if self.proxy {
            struct_ser.serialize_field("proxy", &self.proxy)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CreateAttachmentUrlsRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "ids",
            "disposition",
            "proxy",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Ids,
            Disposition,
            Proxy,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "ids" => Ok(GeneratedField::Ids),
                            "disposition" => Ok(GeneratedField::Disposition),
                            "proxy" => Ok(GeneratedField::Proxy),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CreateAttachmentUrlsRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.sharkfin.v1.CreateAttachmentUrlsRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CreateAttachmentUrlsRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut ids__ = None;
                let mut disposition__ = None;
                let mut proxy__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Ids => {
                            if ids__.is_some() {
                                return Err(serde::de::Error::duplicate_field("ids"));
                            }
                            ids__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Disposition => {
                            if disposition__.is_some() {
                                return Err(serde::de::Error::duplicate_field("disposition"));
                            }
                            disposition__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Proxy => {
                            if proxy__.is_some() {
                                return Err(serde::de::Error::duplicate_field("proxy"));
                            }
                            proxy__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CreateAttachmentUrlsRequest {
                    ids: ids__.unwrap_or_default(),
                    disposition: disposition__.unwrap_or_default(),
                    proxy: proxy__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.sharkfin.v1.CreateAttachmentUrlsRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CreateAttachmentUrlsResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.urls.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.sharkfin.v1.CreateAttachmentUrlsResponse", len)?;
        if !self.urls.is_empty() {
            struct_ser.serialize_field("urls", &self.urls)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CreateAttachmentUrlsResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "urls",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Urls,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "urls" => Ok(GeneratedField::Urls),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CreateAttachmentUrlsResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.sharkfin.v1.CreateAttachmentUrlsResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CreateAttachmentUrlsResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut urls__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Urls => {
                            if urls__.is_some() {
                                return Err(serde::de::Error::duplicate_field("urls"));
                            }
                            urls__ = Some(
                                map_.next_value::<std::collections::HashMap<_, _>>()?
                            );
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CreateAttachmentUrlsResponse {
                    urls: urls__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.sharkfin.v1.CreateAttachmentUrlsResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CreateChannelRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.name.is_empty() {
            len += 1;
        }
        if self.public.is_some() {
            len += 1;
        }
        if !self.parent.is_empty() {
            len += 1;
        }
        if !self.members.is_empty() {
            len += 1;
        }
        if !self.team.is_empty() {
            len += 1;
        }
        if !self.display_name.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.sharkfin.v1.CreateChannelRequest", len)?;
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if let Some(v) = self.public.as_ref() {
            struct_ser.serialize_field("public", v)?;
        }
        if !self.parent.is_empty() {
            struct_ser.serialize_field("parent", &self.parent)?;
        }
        if !self.members.is_empty() {
            struct_ser.serialize_field("members", &self.members)?;
        }
        if !self.team.is_empty() {
            struct_ser.serialize_field("team", &self.team)?;
        }
        if !self.display_name.is_empty() {
            struct_ser.serialize_field("display_name", &self.display_name)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CreateChannelRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "name",
            "public",
            "parent",
            "members",
            "team",
            "display_name",
            "displayName",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Name,
            Public,
            Parent,
            Members,
            Team,
            DisplayName,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "name" => Ok(GeneratedField::Name),
                            "public" => Ok(GeneratedField::Public),
                            "parent" => Ok(GeneratedField::Parent),
                            "members" => Ok(GeneratedField::Members),
                            "team" => Ok(GeneratedField::Team),
                            "displayName" | "display_name" => Ok(GeneratedField::DisplayName),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CreateChannelRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.sharkfin.v1.CreateChannelRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CreateChannelRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut name__ = None;
                let mut public__ = None;
                let mut parent__ = None;
                let mut members__ = None;
                let mut team__ = None;
                let mut display_name__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Public => {
                            if public__.is_some() {
                                return Err(serde::de::Error::duplicate_field("public"));
                            }
                            public__ = map_.next_value()?;
                        }
                        GeneratedField::Parent => {
                            if parent__.is_some() {
                                return Err(serde::de::Error::duplicate_field("parent"));
                            }
                            parent__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Members => {
                            if members__.is_some() {
                                return Err(serde::de::Error::duplicate_field("members"));
                            }
                            members__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Team => {
                            if team__.is_some() {
                                return Err(serde::de::Error::duplicate_field("team"));
                            }
                            team__ = Some(map_.next_value()?);
                        }
                        GeneratedField::DisplayName => {
                            if display_name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("displayName"));
                            }
                            display_name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CreateChannelRequest {
                    name: name__.unwrap_or_default(),
                    public: public__,
                    parent: parent__.unwrap_or_default(),
                    members: members__.unwrap_or_default(),
                    team: team__.unwrap_or_default(),
                    display_name: display_name__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.sharkfin.v1.CreateChannelRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CreateChannelResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.id != 0 {
            len += 1;
        }
        if !self.uuid.is_empty() {
            len += 1;
        }
        if !self.name.is_empty() {
            len += 1;
        }
        if !self.display_name.is_empty() {
            len += 1;
        }
        if self.public {
            len += 1;
        }
        if self.parent_id.is_some() {
            len += 1;
        }
        if !self.parent_uuid.is_empty() {
            len += 1;
        }
        if !self.parent_name.is_empty() {
            len += 1;
        }
        if self.team.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.sharkfin.v1.CreateChannelResponse", len)?;
        if self.id != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("id", ToString::to_string(&self.id).as_str())?;
        }
        if !self.uuid.is_empty() {
            struct_ser.serialize_field("uuid", &self.uuid)?;
        }
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if !self.display_name.is_empty() {
            struct_ser.serialize_field("display_name", &self.display_name)?;
        }
        if self.public {
            struct_ser.serialize_field("public", &self.public)?;
        }
        if let Some(v) = self.parent_id.as_ref() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("parent_id", ToString::to_string(&v).as_str())?;
        }
        if !self.parent_uuid.is_empty() {
            struct_ser.serialize_field("parent_uuid", &self.parent_uuid)?;
        }
        if !self.parent_name.is_empty() {
            struct_ser.serialize_field("parent_name", &self.parent_name)?;
        }
        if let Some(v) = self.team.as_ref() {
            struct_ser.serialize_field("team", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CreateChannelResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "uuid",
            "name",
            "display_name",
            "displayName",
            "public",
            "parent_id",
            "parentId",
            "parent_uuid",
            "parentUuid",
            "parent_name",
            "parentName",
            "team",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            Uuid,
            Name,
            DisplayName,
            Public,
            ParentId,
            ParentUuid,
            ParentName,
            Team,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "id" => Ok(GeneratedField::Id),
                            "uuid" => Ok(GeneratedField::Uuid),
                            "name" => Ok(GeneratedField::Name),
                            "displayName" | "display_name" => Ok(GeneratedField::DisplayName),
                            "public" => Ok(GeneratedField::Public),
                            "parentId" | "parent_id" => Ok(GeneratedField::ParentId),
                            "parentUuid" | "parent_uuid" => Ok(GeneratedField::ParentUuid),
                            "parentName" | "parent_name" => Ok(GeneratedField::ParentName),
                            "team" => Ok(GeneratedField::Team),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CreateChannelResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.sharkfin.v1.CreateChannelResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CreateChannelResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut uuid__ = None;
                let mut name__ = None;
                let mut display_name__ = None;
                let mut public__ = None;
                let mut parent_id__ = None;
                let mut parent_uuid__ = None;
                let mut parent_name__ = None;
                let mut team__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Uuid => {
                            if uuid__.is_some() {
                                return Err(serde::de::Error::duplicate_field("uuid"));
                            }
                            uuid__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::DisplayName => {
                            if display_name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("displayName"));
                            }
                            display_name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Public => {
                            if public__.is_some() {
                                return Err(serde::de::Error::duplicate_field("public"));
                            }
                            public__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ParentId => {
                            if parent_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("parentId"));
                            }
                            parent_id__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::ParentUuid => {
                            if parent_uuid__.is_some() {
                                return Err(serde::de::Error::duplicate_field("parentUuid"));
                            }
                            parent_uuid__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ParentName => {
                            if parent_name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("parentName"));
                            }
                            parent_name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Team => {
                            if team__.is_some() {
                                return Err(serde::de::Error::duplicate_field("team"));
                            }
                            team__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CreateChannelResponse {
                    id: id__.unwrap_or_default(),
                    uuid: uuid__.unwrap_or_default(),
                    name: name__.unwrap_or_default(),
                    display_name: display_name__.unwrap_or_default(),
                    public: public__.unwrap_or_default(),
                    parent_id: parent_id__,
                    parent_uuid: parent_uuid__.unwrap_or_default(),
                    parent_name: parent_name__.unwrap_or_default(),
                    team: team__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.sharkfin.v1.CreateChannelResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CreateSessionResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.token.is_empty() {
            len += 1;
        }
        if !self.expires_at.is_empty() {
            len += 1;
        }
        if self.identity.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.sharkfin.v1.CreateSessionResponse", len)?;
        if !self.token.is_empty() {
            struct_ser.serialize_field("token", &self.token)?;
        }
        if !self.expires_at.is_empty() {
            struct_ser.serialize_field("expires_at", &self.expires_at)?;
        }
        if let Some(v) = self.identity.as_ref() {
            struct_ser.serialize_field("identity", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CreateSessionResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "token",
            "expires_at",
            "expiresAt",
            "identity",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Token,
            ExpiresAt,
            Identity,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "token" => Ok(GeneratedField::Token),
                            "expiresAt" | "expires_at" => Ok(GeneratedField::ExpiresAt),
                            "identity" => Ok(GeneratedField::Identity),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CreateSessionResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.sharkfin.v1.CreateSessionResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CreateSessionResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut token__ = None;
                let mut expires_at__ = None;
                let mut identity__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Token => {
                            if token__.is_some() {
                                return Err(serde::de::Error::duplicate_field("token"));
                            }
                            token__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ExpiresAt => {
                            if expires_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("expiresAt"));
                            }
                            expires_at__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Identity => {
                            if identity__.is_some() {
                                return Err(serde::de::Error::duplicate_field("identity"));
                            }
                            identity__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CreateSessionResponse {
                    token: token__.unwrap_or_default(),
                    expires_at: expires_at__.unwrap_or_default(),
                    identity: identity__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.sharkfin.v1.CreateSessionResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for GetSessionResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.auth_method.is_empty() {
            len += 1;
        }
        if self.identity.is_some() {
            len += 1;
        }
        if !self.expires_at.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.sharkfin.v1.GetSessionResponse", len)?;
        if !self.auth_method.is_empty() {
            struct_ser.serialize_field("auth_method", &self.auth_method)?;
        }
        if let Some(v) = self.identity.as_ref() {
            struct_ser.serialize_field("identity", v)?;
        }
        if !self.expires_at.is_empty() {
            struct_ser.serialize_field("expires_at", &self.expires_at)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for GetSessionResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "auth_method",
            "authMethod",
            "identity",
            "expires_at",
            "expiresAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            AuthMethod,
            Identity,
            ExpiresAt,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "authMethod" | "auth_method" => Ok(GeneratedField::AuthMethod),
                            "identity" => Ok(GeneratedField::Identity),
                            "expiresAt" | "expires_at" => Ok(GeneratedField::ExpiresAt),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = GetSessionResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.sharkfin.v1.GetSessionResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<GetSessionResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut auth_method__ = None;
                let mut identity__ = None;
                let mut expires_at__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::AuthMethod => {
                            if auth_method__.is_some() {
                                return Err(serde::de::Error::duplicate_field("authMethod"));
                            }
                            auth_method__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Identity => {
                            if identity__.is_some() {
                                return Err(serde::de::Error::duplicate_field("identity"));
                            }
                            identity__ = map_.next_value()?;
                        }
                        GeneratedField::ExpiresAt => {
                            if expires_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("expiresAt"));
                            }
                            expires_at__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(GetSessionResponse {
                    auth_method: auth_method__.unwrap_or_default(),
                    identity: identity__,
                    expires_at: expires_at__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.sharkfin.v1.GetSessionResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for HandleChanged {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.meta.is_some() {
            len += 1;
        }
        if !self.slug.is_empty() {
            len += 1;
        }
        if !self.mode.is_empty() {
            len += 1;
        }
        if !self.holder.is_empty() {
            len += 1;
        }
        if !self.previous_holder.is_empty() {
            len += 1;
        }
        if self.changed {
            len += 1;
        }
        if !self.action.is_empty() {
            len += 1;
        }
        if self.actor.is_some() {
            len += 1;
        }
        if self.occurred_at.is_some() {
            len += 1;
        }
        if self.metadata.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.sharkfin.v1.HandleChanged", len)?;
        if let Some(v) = self.meta.as_ref() {
            struct_ser.serialize_field("meta", v)?;
        }
        if !self.slug.is_empty() {
            struct_ser.serialize_field("slug", &self.slug)?;
        }
        if !self.mode.is_empty() {
            struct_ser.serialize_field("mode", &self.mode)?;
        }
        if !self.holder.is_empty() {
            struct_ser.serialize_field("holder", &self.holder)?;
        }
        if !self.previous_holder.is_empty() {
            struct_ser.serialize_field("previous_holder", &self.previous_holder)?;
        }
        if self.changed {
            struct_ser.serialize_field("changed", &self.changed)?;
        }
        if !self.action.is_empty() {
            struct_ser.serialize_field("action", &self.action)?;
        }
        if let Some(v) = self.actor.as_ref() {
            struct_ser.serialize_field("actor", v)?;
        }
        if let Some(v) = self.occurred_at.as_ref() {
            struct_ser.serialize_field("occurred_at", v)?;
        }
        if let Some(v) = self.metadata.as_ref() {
            struct_ser.serialize_field("metadata", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for HandleChanged {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "meta",
            "slug",
            "mode",
            "holder",
            "previous_holder",
            "previousHolder",
            "changed",
            "action",
            "actor",
            "occurred_at",
            "occurredAt",
            "metadata",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Meta,
            Slug,
            Mode,
            Holder,
            PreviousHolder,
            Changed,
            Action,
            Actor,
            OccurredAt,
            Metadata,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "meta" => Ok(GeneratedField::Meta),
                            "slug" => Ok(GeneratedField::Slug),
                            "mode" => Ok(GeneratedField::Mode),
                            "holder" => Ok(GeneratedField::Holder),
                            "previousHolder" | "previous_holder" => Ok(GeneratedField::PreviousHolder),
                            "changed" => Ok(GeneratedField::Changed),
                            "action" => Ok(GeneratedField::Action),
                            "actor" => Ok(GeneratedField::Actor),
                            "occurredAt" | "occurred_at" => Ok(GeneratedField::OccurredAt),
                            "metadata" => Ok(GeneratedField::Metadata),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = HandleChanged;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.sharkfin.v1.HandleChanged")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<HandleChanged, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut meta__ = None;
                let mut slug__ = None;
                let mut mode__ = None;
                let mut holder__ = None;
                let mut previous_holder__ = None;
                let mut changed__ = None;
                let mut action__ = None;
                let mut actor__ = None;
                let mut occurred_at__ = None;
                let mut metadata__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Meta => {
                            if meta__.is_some() {
                                return Err(serde::de::Error::duplicate_field("meta"));
                            }
                            meta__ = map_.next_value()?;
                        }
                        GeneratedField::Slug => {
                            if slug__.is_some() {
                                return Err(serde::de::Error::duplicate_field("slug"));
                            }
                            slug__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Mode => {
                            if mode__.is_some() {
                                return Err(serde::de::Error::duplicate_field("mode"));
                            }
                            mode__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Holder => {
                            if holder__.is_some() {
                                return Err(serde::de::Error::duplicate_field("holder"));
                            }
                            holder__ = Some(map_.next_value()?);
                        }
                        GeneratedField::PreviousHolder => {
                            if previous_holder__.is_some() {
                                return Err(serde::de::Error::duplicate_field("previousHolder"));
                            }
                            previous_holder__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Changed => {
                            if changed__.is_some() {
                                return Err(serde::de::Error::duplicate_field("changed"));
                            }
                            changed__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Action => {
                            if action__.is_some() {
                                return Err(serde::de::Error::duplicate_field("action"));
                            }
                            action__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Actor => {
                            if actor__.is_some() {
                                return Err(serde::de::Error::duplicate_field("actor"));
                            }
                            actor__ = map_.next_value()?;
                        }
                        GeneratedField::OccurredAt => {
                            if occurred_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("occurredAt"));
                            }
                            occurred_at__ = map_.next_value()?;
                        }
                        GeneratedField::Metadata => {
                            if metadata__.is_some() {
                                return Err(serde::de::Error::duplicate_field("metadata"));
                            }
                            metadata__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(HandleChanged {
                    meta: meta__,
                    slug: slug__.unwrap_or_default(),
                    mode: mode__.unwrap_or_default(),
                    holder: holder__.unwrap_or_default(),
                    previous_holder: previous_holder__.unwrap_or_default(),
                    changed: changed__.unwrap_or_default(),
                    action: action__.unwrap_or_default(),
                    actor: actor__,
                    occurred_at: occurred_at__,
                    metadata: metadata__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.sharkfin.v1.HandleChanged", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ListWebhooksResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.webhooks.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.sharkfin.v1.ListWebhooksResponse", len)?;
        if !self.webhooks.is_empty() {
            struct_ser.serialize_field("webhooks", &self.webhooks)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ListWebhooksResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "webhooks",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Webhooks,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "webhooks" => Ok(GeneratedField::Webhooks),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ListWebhooksResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.sharkfin.v1.ListWebhooksResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ListWebhooksResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut webhooks__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Webhooks => {
                            if webhooks__.is_some() {
                                return Err(serde::de::Error::duplicate_field("webhooks"));
                            }
                            webhooks__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ListWebhooksResponse {
                    webhooks: webhooks__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.sharkfin.v1.ListWebhooksResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for MediaConfig {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.enabled {
            len += 1;
        }
        if self.max_upload_bytes != 0 {
            len += 1;
        }
        if self.max_attachments != 0 {
            len += 1;
        }
        if !self.inline_types.is_empty() {
            len += 1;
        }
        if self.pending_ttl_seconds != 0 {
            len += 1;
        }
        if self.image_url_ttl_seconds != 0 {
            len += 1;
        }
        if self.av_url_ttl_seconds != 0 {
            len += 1;
        }
        if self.upload_rate_per_minute != 0 {
            len += 1;
        }
        if self.supports_range_requests {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.sharkfin.v1.MediaConfig", len)?;
        if self.enabled {
            struct_ser.serialize_field("enabled", &self.enabled)?;
        }
        if self.max_upload_bytes != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("max_upload_bytes", ToString::to_string(&self.max_upload_bytes).as_str())?;
        }
        if self.max_attachments != 0 {
            struct_ser.serialize_field("max_attachments", &self.max_attachments)?;
        }
        if !self.inline_types.is_empty() {
            struct_ser.serialize_field("inline_types", &self.inline_types)?;
        }
        if self.pending_ttl_seconds != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("pending_ttl_seconds", ToString::to_string(&self.pending_ttl_seconds).as_str())?;
        }
        if self.image_url_ttl_seconds != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("image_url_ttl_seconds", ToString::to_string(&self.image_url_ttl_seconds).as_str())?;
        }
        if self.av_url_ttl_seconds != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("av_url_ttl_seconds", ToString::to_string(&self.av_url_ttl_seconds).as_str())?;
        }
        if self.upload_rate_per_minute != 0 {
            struct_ser.serialize_field("upload_rate_per_minute", &self.upload_rate_per_minute)?;
        }
        if self.supports_range_requests {
            struct_ser.serialize_field("supports_range_requests", &self.supports_range_requests)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for MediaConfig {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "enabled",
            "max_upload_bytes",
            "maxUploadBytes",
            "max_attachments",
            "maxAttachments",
            "inline_types",
            "inlineTypes",
            "pending_ttl_seconds",
            "pendingTtlSeconds",
            "image_url_ttl_seconds",
            "imageUrlTtlSeconds",
            "av_url_ttl_seconds",
            "avUrlTtlSeconds",
            "upload_rate_per_minute",
            "uploadRatePerMinute",
            "supports_range_requests",
            "supportsRangeRequests",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Enabled,
            MaxUploadBytes,
            MaxAttachments,
            InlineTypes,
            PendingTtlSeconds,
            ImageUrlTtlSeconds,
            AvUrlTtlSeconds,
            UploadRatePerMinute,
            SupportsRangeRequests,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "enabled" => Ok(GeneratedField::Enabled),
                            "maxUploadBytes" | "max_upload_bytes" => Ok(GeneratedField::MaxUploadBytes),
                            "maxAttachments" | "max_attachments" => Ok(GeneratedField::MaxAttachments),
                            "inlineTypes" | "inline_types" => Ok(GeneratedField::InlineTypes),
                            "pendingTtlSeconds" | "pending_ttl_seconds" => Ok(GeneratedField::PendingTtlSeconds),
                            "imageUrlTtlSeconds" | "image_url_ttl_seconds" => Ok(GeneratedField::ImageUrlTtlSeconds),
                            "avUrlTtlSeconds" | "av_url_ttl_seconds" => Ok(GeneratedField::AvUrlTtlSeconds),
                            "uploadRatePerMinute" | "upload_rate_per_minute" => Ok(GeneratedField::UploadRatePerMinute),
                            "supportsRangeRequests" | "supports_range_requests" => Ok(GeneratedField::SupportsRangeRequests),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = MediaConfig;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.sharkfin.v1.MediaConfig")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<MediaConfig, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut enabled__ = None;
                let mut max_upload_bytes__ = None;
                let mut max_attachments__ = None;
                let mut inline_types__ = None;
                let mut pending_ttl_seconds__ = None;
                let mut image_url_ttl_seconds__ = None;
                let mut av_url_ttl_seconds__ = None;
                let mut upload_rate_per_minute__ = None;
                let mut supports_range_requests__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Enabled => {
                            if enabled__.is_some() {
                                return Err(serde::de::Error::duplicate_field("enabled"));
                            }
                            enabled__ = Some(map_.next_value()?);
                        }
                        GeneratedField::MaxUploadBytes => {
                            if max_upload_bytes__.is_some() {
                                return Err(serde::de::Error::duplicate_field("maxUploadBytes"));
                            }
                            max_upload_bytes__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::MaxAttachments => {
                            if max_attachments__.is_some() {
                                return Err(serde::de::Error::duplicate_field("maxAttachments"));
                            }
                            max_attachments__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::InlineTypes => {
                            if inline_types__.is_some() {
                                return Err(serde::de::Error::duplicate_field("inlineTypes"));
                            }
                            inline_types__ = Some(map_.next_value()?);
                        }
                        GeneratedField::PendingTtlSeconds => {
                            if pending_ttl_seconds__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pendingTtlSeconds"));
                            }
                            pending_ttl_seconds__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::ImageUrlTtlSeconds => {
                            if image_url_ttl_seconds__.is_some() {
                                return Err(serde::de::Error::duplicate_field("imageUrlTtlSeconds"));
                            }
                            image_url_ttl_seconds__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::AvUrlTtlSeconds => {
                            if av_url_ttl_seconds__.is_some() {
                                return Err(serde::de::Error::duplicate_field("avUrlTtlSeconds"));
                            }
                            av_url_ttl_seconds__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::UploadRatePerMinute => {
                            if upload_rate_per_minute__.is_some() {
                                return Err(serde::de::Error::duplicate_field("uploadRatePerMinute"));
                            }
                            upload_rate_per_minute__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::SupportsRangeRequests => {
                            if supports_range_requests__.is_some() {
                                return Err(serde::de::Error::duplicate_field("supportsRangeRequests"));
                            }
                            supports_range_requests__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(MediaConfig {
                    enabled: enabled__.unwrap_or_default(),
                    max_upload_bytes: max_upload_bytes__.unwrap_or_default(),
                    max_attachments: max_attachments__.unwrap_or_default(),
                    inline_types: inline_types__.unwrap_or_default(),
                    pending_ttl_seconds: pending_ttl_seconds__.unwrap_or_default(),
                    image_url_ttl_seconds: image_url_ttl_seconds__.unwrap_or_default(),
                    av_url_ttl_seconds: av_url_ttl_seconds__.unwrap_or_default(),
                    upload_rate_per_minute: upload_rate_per_minute__.unwrap_or_default(),
                    supports_range_requests: supports_range_requests__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.sharkfin.v1.MediaConfig", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for MessagePosted {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.meta.is_some() {
            len += 1;
        }
        if !self.message_id.is_empty() {
            len += 1;
        }
        if self.seq != 0 {
            len += 1;
        }
        if !self.channel.is_empty() {
            len += 1;
        }
        if !self.channel_uuid.is_empty() {
            len += 1;
        }
        if !self.channel_type.is_empty() {
            len += 1;
        }
        if self.channel_public {
            len += 1;
        }
        if self.sender.is_some() {
            len += 1;
        }
        if !self.body.is_empty() {
            len += 1;
        }
        if !self.mentions.is_empty() {
            len += 1;
        }
        if !self.mention_identity_ids.is_empty() {
            len += 1;
        }
        if self.mentions_explicit {
            len += 1;
        }
        if self.thread_id.is_some() {
            len += 1;
        }
        if !self.attachments.is_empty() {
            len += 1;
        }
        if self.sent_at.is_some() {
            len += 1;
        }
        if self.metadata.is_some() {
            len += 1;
        }
        if self.a2ui_surfaces.is_some() {
            len += 1;
        }
        if !self.labels.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.sharkfin.v1.MessagePosted", len)?;
        if let Some(v) = self.meta.as_ref() {
            struct_ser.serialize_field("meta", v)?;
        }
        if !self.message_id.is_empty() {
            struct_ser.serialize_field("message_id", &self.message_id)?;
        }
        if self.seq != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("seq", ToString::to_string(&self.seq).as_str())?;
        }
        if !self.channel.is_empty() {
            struct_ser.serialize_field("channel", &self.channel)?;
        }
        if !self.channel_uuid.is_empty() {
            struct_ser.serialize_field("channel_uuid", &self.channel_uuid)?;
        }
        if !self.channel_type.is_empty() {
            struct_ser.serialize_field("channel_type", &self.channel_type)?;
        }
        if self.channel_public {
            struct_ser.serialize_field("channel_public", &self.channel_public)?;
        }
        if let Some(v) = self.sender.as_ref() {
            struct_ser.serialize_field("sender", v)?;
        }
        if !self.body.is_empty() {
            struct_ser.serialize_field("body", &self.body)?;
        }
        if !self.mentions.is_empty() {
            struct_ser.serialize_field("mentions", &self.mentions)?;
        }
        if !self.mention_identity_ids.is_empty() {
            struct_ser.serialize_field("mention_identity_ids", &self.mention_identity_ids)?;
        }
        if self.mentions_explicit {
            struct_ser.serialize_field("mentions_explicit", &self.mentions_explicit)?;
        }
        if let Some(v) = self.thread_id.as_ref() {
            struct_ser.serialize_field("thread_id", v)?;
        }
        if !self.attachments.is_empty() {
            struct_ser.serialize_field("attachments", &self.attachments)?;
        }
        if let Some(v) = self.sent_at.as_ref() {
            struct_ser.serialize_field("sent_at", v)?;
        }
        if let Some(v) = self.metadata.as_ref() {
            struct_ser.serialize_field("metadata", v)?;
        }
        if let Some(v) = self.a2ui_surfaces.as_ref() {
            struct_ser.serialize_field("a2ui_surfaces", v)?;
        }
        if !self.labels.is_empty() {
            struct_ser.serialize_field("labels", &self.labels)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for MessagePosted {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "meta",
            "message_id",
            "messageId",
            "seq",
            "channel",
            "channel_uuid",
            "channelUuid",
            "channel_type",
            "channelType",
            "channel_public",
            "channelPublic",
            "sender",
            "body",
            "mentions",
            "mention_identity_ids",
            "mentionIdentityIds",
            "mentions_explicit",
            "mentionsExplicit",
            "thread_id",
            "threadId",
            "attachments",
            "sent_at",
            "sentAt",
            "metadata",
            "a2ui_surfaces",
            "a2uiSurfaces",
            "labels",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Meta,
            MessageId,
            Seq,
            Channel,
            ChannelUuid,
            ChannelType,
            ChannelPublic,
            Sender,
            Body,
            Mentions,
            MentionIdentityIds,
            MentionsExplicit,
            ThreadId,
            Attachments,
            SentAt,
            Metadata,
            A2uiSurfaces,
            Labels,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "meta" => Ok(GeneratedField::Meta),
                            "messageId" | "message_id" => Ok(GeneratedField::MessageId),
                            "seq" => Ok(GeneratedField::Seq),
                            "channel" => Ok(GeneratedField::Channel),
                            "channelUuid" | "channel_uuid" => Ok(GeneratedField::ChannelUuid),
                            "channelType" | "channel_type" => Ok(GeneratedField::ChannelType),
                            "channelPublic" | "channel_public" => Ok(GeneratedField::ChannelPublic),
                            "sender" => Ok(GeneratedField::Sender),
                            "body" => Ok(GeneratedField::Body),
                            "mentions" => Ok(GeneratedField::Mentions),
                            "mentionIdentityIds" | "mention_identity_ids" => Ok(GeneratedField::MentionIdentityIds),
                            "mentionsExplicit" | "mentions_explicit" => Ok(GeneratedField::MentionsExplicit),
                            "threadId" | "thread_id" => Ok(GeneratedField::ThreadId),
                            "attachments" => Ok(GeneratedField::Attachments),
                            "sentAt" | "sent_at" => Ok(GeneratedField::SentAt),
                            "metadata" => Ok(GeneratedField::Metadata),
                            "a2uiSurfaces" | "a2ui_surfaces" => Ok(GeneratedField::A2uiSurfaces),
                            "labels" => Ok(GeneratedField::Labels),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = MessagePosted;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.sharkfin.v1.MessagePosted")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<MessagePosted, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut meta__ = None;
                let mut message_id__ = None;
                let mut seq__ = None;
                let mut channel__ = None;
                let mut channel_uuid__ = None;
                let mut channel_type__ = None;
                let mut channel_public__ = None;
                let mut sender__ = None;
                let mut body__ = None;
                let mut mentions__ = None;
                let mut mention_identity_ids__ = None;
                let mut mentions_explicit__ = None;
                let mut thread_id__ = None;
                let mut attachments__ = None;
                let mut sent_at__ = None;
                let mut metadata__ = None;
                let mut a2ui_surfaces__ = None;
                let mut labels__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Meta => {
                            if meta__.is_some() {
                                return Err(serde::de::Error::duplicate_field("meta"));
                            }
                            meta__ = map_.next_value()?;
                        }
                        GeneratedField::MessageId => {
                            if message_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("messageId"));
                            }
                            message_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Seq => {
                            if seq__.is_some() {
                                return Err(serde::de::Error::duplicate_field("seq"));
                            }
                            seq__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Channel => {
                            if channel__.is_some() {
                                return Err(serde::de::Error::duplicate_field("channel"));
                            }
                            channel__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ChannelUuid => {
                            if channel_uuid__.is_some() {
                                return Err(serde::de::Error::duplicate_field("channelUuid"));
                            }
                            channel_uuid__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ChannelType => {
                            if channel_type__.is_some() {
                                return Err(serde::de::Error::duplicate_field("channelType"));
                            }
                            channel_type__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ChannelPublic => {
                            if channel_public__.is_some() {
                                return Err(serde::de::Error::duplicate_field("channelPublic"));
                            }
                            channel_public__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Sender => {
                            if sender__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sender"));
                            }
                            sender__ = map_.next_value()?;
                        }
                        GeneratedField::Body => {
                            if body__.is_some() {
                                return Err(serde::de::Error::duplicate_field("body"));
                            }
                            body__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Mentions => {
                            if mentions__.is_some() {
                                return Err(serde::de::Error::duplicate_field("mentions"));
                            }
                            mentions__ = Some(map_.next_value()?);
                        }
                        GeneratedField::MentionIdentityIds => {
                            if mention_identity_ids__.is_some() {
                                return Err(serde::de::Error::duplicate_field("mentionIdentityIds"));
                            }
                            mention_identity_ids__ = Some(map_.next_value()?);
                        }
                        GeneratedField::MentionsExplicit => {
                            if mentions_explicit__.is_some() {
                                return Err(serde::de::Error::duplicate_field("mentionsExplicit"));
                            }
                            mentions_explicit__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ThreadId => {
                            if thread_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("threadId"));
                            }
                            thread_id__ = map_.next_value()?;
                        }
                        GeneratedField::Attachments => {
                            if attachments__.is_some() {
                                return Err(serde::de::Error::duplicate_field("attachments"));
                            }
                            attachments__ = Some(map_.next_value()?);
                        }
                        GeneratedField::SentAt => {
                            if sent_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sentAt"));
                            }
                            sent_at__ = map_.next_value()?;
                        }
                        GeneratedField::Metadata => {
                            if metadata__.is_some() {
                                return Err(serde::de::Error::duplicate_field("metadata"));
                            }
                            metadata__ = map_.next_value()?;
                        }
                        GeneratedField::A2uiSurfaces => {
                            if a2ui_surfaces__.is_some() {
                                return Err(serde::de::Error::duplicate_field("a2uiSurfaces"));
                            }
                            a2ui_surfaces__ = map_.next_value()?;
                        }
                        GeneratedField::Labels => {
                            if labels__.is_some() {
                                return Err(serde::de::Error::duplicate_field("labels"));
                            }
                            labels__ = Some(
                                map_.next_value::<std::collections::HashMap<_, _>>()?
                            );
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(MessagePosted {
                    meta: meta__,
                    message_id: message_id__.unwrap_or_default(),
                    seq: seq__.unwrap_or_default(),
                    channel: channel__.unwrap_or_default(),
                    channel_uuid: channel_uuid__.unwrap_or_default(),
                    channel_type: channel_type__.unwrap_or_default(),
                    channel_public: channel_public__.unwrap_or_default(),
                    sender: sender__,
                    body: body__.unwrap_or_default(),
                    mentions: mentions__.unwrap_or_default(),
                    mention_identity_ids: mention_identity_ids__.unwrap_or_default(),
                    mentions_explicit: mentions_explicit__.unwrap_or_default(),
                    thread_id: thread_id__,
                    attachments: attachments__.unwrap_or_default(),
                    sent_at: sent_at__,
                    metadata: metadata__,
                    a2ui_surfaces: a2ui_surfaces__,
                    labels: labels__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.sharkfin.v1.MessagePosted", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for MessageWebhook {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.id.is_empty() {
            len += 1;
        }
        if !self.url.is_empty() {
            len += 1;
        }
        if !self.format.is_empty() {
            len += 1;
        }
        if self.active {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.sharkfin.v1.MessageWebhook", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.url.is_empty() {
            struct_ser.serialize_field("url", &self.url)?;
        }
        if !self.format.is_empty() {
            struct_ser.serialize_field("format", &self.format)?;
        }
        if self.active {
            struct_ser.serialize_field("active", &self.active)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for MessageWebhook {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "url",
            "format",
            "active",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            Url,
            Format,
            Active,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "id" => Ok(GeneratedField::Id),
                            "url" => Ok(GeneratedField::Url),
                            "format" => Ok(GeneratedField::Format),
                            "active" => Ok(GeneratedField::Active),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = MessageWebhook;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.sharkfin.v1.MessageWebhook")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<MessageWebhook, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut url__ = None;
                let mut format__ = None;
                let mut active__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Url => {
                            if url__.is_some() {
                                return Err(serde::de::Error::duplicate_field("url"));
                            }
                            url__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Format => {
                            if format__.is_some() {
                                return Err(serde::de::Error::duplicate_field("format"));
                            }
                            format__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Active => {
                            if active__.is_some() {
                                return Err(serde::de::Error::duplicate_field("active"));
                            }
                            active__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(MessageWebhook {
                    id: id__.unwrap_or_default(),
                    url: url__.unwrap_or_default(),
                    format: format__.unwrap_or_default(),
                    active: active__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.sharkfin.v1.MessageWebhook", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for QuestionAnswer {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.message_id != 0 {
            len += 1;
        }
        if !self.responder.is_empty() {
            len += 1;
        }
        if !self.choices.is_empty() {
            len += 1;
        }
        if self.other_text.is_some() {
            len += 1;
        }
        if self.reply_message_id.is_some() {
            len += 1;
        }
        if self.reply_seq.is_some() {
            len += 1;
        }
        if self.responded_at.is_some() {
            len += 1;
        }
        if self.withdrawn {
            len += 1;
        }
        if self.reason.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.sharkfin.v1.QuestionAnswer", len)?;
        if self.message_id != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("message_id", ToString::to_string(&self.message_id).as_str())?;
        }
        if !self.responder.is_empty() {
            struct_ser.serialize_field("responder", &self.responder)?;
        }
        if !self.choices.is_empty() {
            struct_ser.serialize_field("choices", &self.choices)?;
        }
        if let Some(v) = self.other_text.as_ref() {
            struct_ser.serialize_field("other_text", v)?;
        }
        if let Some(v) = self.reply_message_id.as_ref() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("reply_message_id", ToString::to_string(&v).as_str())?;
        }
        if let Some(v) = self.reply_seq.as_ref() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("reply_seq", ToString::to_string(&v).as_str())?;
        }
        if let Some(v) = self.responded_at.as_ref() {
            struct_ser.serialize_field("responded_at", v)?;
        }
        if self.withdrawn {
            struct_ser.serialize_field("withdrawn", &self.withdrawn)?;
        }
        if let Some(v) = self.reason.as_ref() {
            struct_ser.serialize_field("reason", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for QuestionAnswer {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "message_id",
            "messageId",
            "responder",
            "choices",
            "other_text",
            "otherText",
            "reply_message_id",
            "replyMessageId",
            "reply_seq",
            "replySeq",
            "responded_at",
            "respondedAt",
            "withdrawn",
            "reason",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            MessageId,
            Responder,
            Choices,
            OtherText,
            ReplyMessageId,
            ReplySeq,
            RespondedAt,
            Withdrawn,
            Reason,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "messageId" | "message_id" => Ok(GeneratedField::MessageId),
                            "responder" => Ok(GeneratedField::Responder),
                            "choices" => Ok(GeneratedField::Choices),
                            "otherText" | "other_text" => Ok(GeneratedField::OtherText),
                            "replyMessageId" | "reply_message_id" => Ok(GeneratedField::ReplyMessageId),
                            "replySeq" | "reply_seq" => Ok(GeneratedField::ReplySeq),
                            "respondedAt" | "responded_at" => Ok(GeneratedField::RespondedAt),
                            "withdrawn" => Ok(GeneratedField::Withdrawn),
                            "reason" => Ok(GeneratedField::Reason),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = QuestionAnswer;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.sharkfin.v1.QuestionAnswer")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<QuestionAnswer, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut message_id__ = None;
                let mut responder__ = None;
                let mut choices__ = None;
                let mut other_text__ = None;
                let mut reply_message_id__ = None;
                let mut reply_seq__ = None;
                let mut responded_at__ = None;
                let mut withdrawn__ = None;
                let mut reason__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::MessageId => {
                            if message_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("messageId"));
                            }
                            message_id__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Responder => {
                            if responder__.is_some() {
                                return Err(serde::de::Error::duplicate_field("responder"));
                            }
                            responder__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Choices => {
                            if choices__.is_some() {
                                return Err(serde::de::Error::duplicate_field("choices"));
                            }
                            choices__ = Some(map_.next_value()?);
                        }
                        GeneratedField::OtherText => {
                            if other_text__.is_some() {
                                return Err(serde::de::Error::duplicate_field("otherText"));
                            }
                            other_text__ = map_.next_value()?;
                        }
                        GeneratedField::ReplyMessageId => {
                            if reply_message_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("replyMessageId"));
                            }
                            reply_message_id__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::ReplySeq => {
                            if reply_seq__.is_some() {
                                return Err(serde::de::Error::duplicate_field("replySeq"));
                            }
                            reply_seq__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::RespondedAt => {
                            if responded_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("respondedAt"));
                            }
                            responded_at__ = map_.next_value()?;
                        }
                        GeneratedField::Withdrawn => {
                            if withdrawn__.is_some() {
                                return Err(serde::de::Error::duplicate_field("withdrawn"));
                            }
                            withdrawn__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Reason => {
                            if reason__.is_some() {
                                return Err(serde::de::Error::duplicate_field("reason"));
                            }
                            reason__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(QuestionAnswer {
                    message_id: message_id__.unwrap_or_default(),
                    responder: responder__.unwrap_or_default(),
                    choices: choices__.unwrap_or_default(),
                    other_text: other_text__,
                    reply_message_id: reply_message_id__,
                    reply_seq: reply_seq__,
                    responded_at: responded_at__,
                    withdrawn: withdrawn__.unwrap_or_default(),
                    reason: reason__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.sharkfin.v1.QuestionAnswer", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for QuestionOption {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.id.is_empty() {
            len += 1;
        }
        if !self.label.is_empty() {
            len += 1;
        }
        if !self.image.is_empty() {
            len += 1;
        }
        if !self.media.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.sharkfin.v1.QuestionOption", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.label.is_empty() {
            struct_ser.serialize_field("label", &self.label)?;
        }
        if !self.image.is_empty() {
            struct_ser.serialize_field("image", &self.image)?;
        }
        if !self.media.is_empty() {
            struct_ser.serialize_field("media", &self.media)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for QuestionOption {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "label",
            "image",
            "media",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            Label,
            Image,
            Media,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "id" => Ok(GeneratedField::Id),
                            "label" => Ok(GeneratedField::Label),
                            "image" => Ok(GeneratedField::Image),
                            "media" => Ok(GeneratedField::Media),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = QuestionOption;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.sharkfin.v1.QuestionOption")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<QuestionOption, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut label__ = None;
                let mut image__ = None;
                let mut media__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Label => {
                            if label__.is_some() {
                                return Err(serde::de::Error::duplicate_field("label"));
                            }
                            label__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Image => {
                            if image__.is_some() {
                                return Err(serde::de::Error::duplicate_field("image"));
                            }
                            image__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Media => {
                            if media__.is_some() {
                                return Err(serde::de::Error::duplicate_field("media"));
                            }
                            media__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(QuestionOption {
                    id: id__.unwrap_or_default(),
                    label: label__.unwrap_or_default(),
                    image: image__.unwrap_or_default(),
                    media: media__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.sharkfin.v1.QuestionOption", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for QuestionPrompt {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.kind.is_empty() {
            len += 1;
        }
        if !self.mode.is_empty() {
            len += 1;
        }
        if !self.question.is_empty() {
            len += 1;
        }
        if !self.options.is_empty() {
            len += 1;
        }
        if !self.r#for.is_empty() {
            len += 1;
        }
        if self.other {
            len += 1;
        }
        if !self.media.is_empty() {
            len += 1;
        }
        if !self.other_label.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.sharkfin.v1.QuestionPrompt", len)?;
        if !self.kind.is_empty() {
            struct_ser.serialize_field("kind", &self.kind)?;
        }
        if !self.mode.is_empty() {
            struct_ser.serialize_field("mode", &self.mode)?;
        }
        if !self.question.is_empty() {
            struct_ser.serialize_field("question", &self.question)?;
        }
        if !self.options.is_empty() {
            struct_ser.serialize_field("options", &self.options)?;
        }
        if !self.r#for.is_empty() {
            struct_ser.serialize_field("for", &self.r#for)?;
        }
        if self.other {
            struct_ser.serialize_field("other", &self.other)?;
        }
        if !self.media.is_empty() {
            struct_ser.serialize_field("media", &self.media)?;
        }
        if !self.other_label.is_empty() {
            struct_ser.serialize_field("other_label", &self.other_label)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for QuestionPrompt {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "kind",
            "mode",
            "question",
            "options",
            "for",
            "other",
            "media",
            "other_label",
            "otherLabel",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Kind,
            Mode,
            Question,
            Options,
            For,
            Other,
            Media,
            OtherLabel,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "kind" => Ok(GeneratedField::Kind),
                            "mode" => Ok(GeneratedField::Mode),
                            "question" => Ok(GeneratedField::Question),
                            "options" => Ok(GeneratedField::Options),
                            "for" => Ok(GeneratedField::For),
                            "other" => Ok(GeneratedField::Other),
                            "media" => Ok(GeneratedField::Media),
                            "otherLabel" | "other_label" => Ok(GeneratedField::OtherLabel),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = QuestionPrompt;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.sharkfin.v1.QuestionPrompt")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<QuestionPrompt, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut kind__ = None;
                let mut mode__ = None;
                let mut question__ = None;
                let mut options__ = None;
                let mut r#for__ = None;
                let mut other__ = None;
                let mut media__ = None;
                let mut other_label__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Kind => {
                            if kind__.is_some() {
                                return Err(serde::de::Error::duplicate_field("kind"));
                            }
                            kind__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Mode => {
                            if mode__.is_some() {
                                return Err(serde::de::Error::duplicate_field("mode"));
                            }
                            mode__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Question => {
                            if question__.is_some() {
                                return Err(serde::de::Error::duplicate_field("question"));
                            }
                            question__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Options => {
                            if options__.is_some() {
                                return Err(serde::de::Error::duplicate_field("options"));
                            }
                            options__ = Some(map_.next_value()?);
                        }
                        GeneratedField::For => {
                            if r#for__.is_some() {
                                return Err(serde::de::Error::duplicate_field("for"));
                            }
                            r#for__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Other => {
                            if other__.is_some() {
                                return Err(serde::de::Error::duplicate_field("other"));
                            }
                            other__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Media => {
                            if media__.is_some() {
                                return Err(serde::de::Error::duplicate_field("media"));
                            }
                            media__ = Some(map_.next_value()?);
                        }
                        GeneratedField::OtherLabel => {
                            if other_label__.is_some() {
                                return Err(serde::de::Error::duplicate_field("otherLabel"));
                            }
                            other_label__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(QuestionPrompt {
                    kind: kind__.unwrap_or_default(),
                    mode: mode__.unwrap_or_default(),
                    question: question__.unwrap_or_default(),
                    options: options__.unwrap_or_default(),
                    r#for: r#for__.unwrap_or_default(),
                    other: other__.unwrap_or_default(),
                    media: media__.unwrap_or_default(),
                    other_label: other_label__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.sharkfin.v1.QuestionPrompt", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ReactionGroup {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.emoji.is_empty() {
            len += 1;
        }
        if self.count != 0 {
            len += 1;
        }
        if !self.users.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.sharkfin.v1.ReactionGroup", len)?;
        if !self.emoji.is_empty() {
            struct_ser.serialize_field("emoji", &self.emoji)?;
        }
        if self.count != 0 {
            struct_ser.serialize_field("count", &self.count)?;
        }
        if !self.users.is_empty() {
            struct_ser.serialize_field("users", &self.users)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ReactionGroup {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "emoji",
            "count",
            "users",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Emoji,
            Count,
            Users,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "emoji" => Ok(GeneratedField::Emoji),
                            "count" => Ok(GeneratedField::Count),
                            "users" => Ok(GeneratedField::Users),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ReactionGroup;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.sharkfin.v1.ReactionGroup")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ReactionGroup, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut emoji__ = None;
                let mut count__ = None;
                let mut users__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Emoji => {
                            if emoji__.is_some() {
                                return Err(serde::de::Error::duplicate_field("emoji"));
                            }
                            emoji__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Count => {
                            if count__.is_some() {
                                return Err(serde::de::Error::duplicate_field("count"));
                            }
                            count__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Users => {
                            if users__.is_some() {
                                return Err(serde::de::Error::duplicate_field("users"));
                            }
                            users__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ReactionGroup {
                    emoji: emoji__.unwrap_or_default(),
                    count: count__.unwrap_or_default(),
                    users: users__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.sharkfin.v1.ReactionGroup", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for RegisterWebhookRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.url.is_empty() {
            len += 1;
        }
        if self.format.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.sharkfin.v1.RegisterWebhookRequest", len)?;
        if !self.url.is_empty() {
            struct_ser.serialize_field("url", &self.url)?;
        }
        if let Some(v) = self.format.as_ref() {
            struct_ser.serialize_field("format", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for RegisterWebhookRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "url",
            "format",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Url,
            Format,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "url" => Ok(GeneratedField::Url),
                            "format" => Ok(GeneratedField::Format),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = RegisterWebhookRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.sharkfin.v1.RegisterWebhookRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<RegisterWebhookRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut url__ = None;
                let mut format__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Url => {
                            if url__.is_some() {
                                return Err(serde::de::Error::duplicate_field("url"));
                            }
                            url__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Format => {
                            if format__.is_some() {
                                return Err(serde::de::Error::duplicate_field("format"));
                            }
                            format__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(RegisterWebhookRequest {
                    url: url__.unwrap_or_default(),
                    format: format__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.sharkfin.v1.RegisterWebhookRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for RegisteredIdentity {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.id.is_empty() {
            len += 1;
        }
        if !self.username.is_empty() {
            len += 1;
        }
        if !self.r#type.is_empty() {
            len += 1;
        }
        if !self.role.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.sharkfin.v1.RegisteredIdentity", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.username.is_empty() {
            struct_ser.serialize_field("username", &self.username)?;
        }
        if !self.r#type.is_empty() {
            struct_ser.serialize_field("type", &self.r#type)?;
        }
        if !self.role.is_empty() {
            struct_ser.serialize_field("role", &self.role)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for RegisteredIdentity {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "username",
            "type",
            "role",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            Username,
            Type,
            Role,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "id" => Ok(GeneratedField::Id),
                            "username" => Ok(GeneratedField::Username),
                            "type" => Ok(GeneratedField::Type),
                            "role" => Ok(GeneratedField::Role),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = RegisteredIdentity;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.sharkfin.v1.RegisteredIdentity")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<RegisteredIdentity, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut username__ = None;
                let mut r#type__ = None;
                let mut role__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Username => {
                            if username__.is_some() {
                                return Err(serde::de::Error::duplicate_field("username"));
                            }
                            username__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Type => {
                            if r#type__.is_some() {
                                return Err(serde::de::Error::duplicate_field("type"));
                            }
                            r#type__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Role => {
                            if role__.is_some() {
                                return Err(serde::de::Error::duplicate_field("role"));
                            }
                            role__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(RegisteredIdentity {
                    id: id__.unwrap_or_default(),
                    username: username__.unwrap_or_default(),
                    r#type: r#type__.unwrap_or_default(),
                    role: role__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.sharkfin.v1.RegisteredIdentity", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ResolveQuestionRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.summary.is_empty() {
            len += 1;
        }
        if self.withdrawn {
            len += 1;
        }
        if !self.resolved_by.is_empty() {
            len += 1;
        }
        if self.silent.is_some() {
            len += 1;
        }
        if !self.choices.is_empty() {
            len += 1;
        }
        if !self.source.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.sharkfin.v1.ResolveQuestionRequest", len)?;
        if !self.summary.is_empty() {
            struct_ser.serialize_field("summary", &self.summary)?;
        }
        if self.withdrawn {
            struct_ser.serialize_field("withdrawn", &self.withdrawn)?;
        }
        if !self.resolved_by.is_empty() {
            struct_ser.serialize_field("resolved_by", &self.resolved_by)?;
        }
        if let Some(v) = self.silent.as_ref() {
            struct_ser.serialize_field("silent", v)?;
        }
        if !self.choices.is_empty() {
            struct_ser.serialize_field("choices", &self.choices)?;
        }
        if !self.source.is_empty() {
            struct_ser.serialize_field("source", &self.source)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ResolveQuestionRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "summary",
            "withdrawn",
            "resolved_by",
            "resolvedBy",
            "silent",
            "choices",
            "source",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Summary,
            Withdrawn,
            ResolvedBy,
            Silent,
            Choices,
            Source,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "summary" => Ok(GeneratedField::Summary),
                            "withdrawn" => Ok(GeneratedField::Withdrawn),
                            "resolvedBy" | "resolved_by" => Ok(GeneratedField::ResolvedBy),
                            "silent" => Ok(GeneratedField::Silent),
                            "choices" => Ok(GeneratedField::Choices),
                            "source" => Ok(GeneratedField::Source),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ResolveQuestionRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.sharkfin.v1.ResolveQuestionRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ResolveQuestionRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut summary__ = None;
                let mut withdrawn__ = None;
                let mut resolved_by__ = None;
                let mut silent__ = None;
                let mut choices__ = None;
                let mut source__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Summary => {
                            if summary__.is_some() {
                                return Err(serde::de::Error::duplicate_field("summary"));
                            }
                            summary__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Withdrawn => {
                            if withdrawn__.is_some() {
                                return Err(serde::de::Error::duplicate_field("withdrawn"));
                            }
                            withdrawn__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ResolvedBy => {
                            if resolved_by__.is_some() {
                                return Err(serde::de::Error::duplicate_field("resolvedBy"));
                            }
                            resolved_by__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Silent => {
                            if silent__.is_some() {
                                return Err(serde::de::Error::duplicate_field("silent"));
                            }
                            silent__ = map_.next_value()?;
                        }
                        GeneratedField::Choices => {
                            if choices__.is_some() {
                                return Err(serde::de::Error::duplicate_field("choices"));
                            }
                            choices__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Source => {
                            if source__.is_some() {
                                return Err(serde::de::Error::duplicate_field("source"));
                            }
                            source__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ResolveQuestionRequest {
                    summary: summary__.unwrap_or_default(),
                    withdrawn: withdrawn__.unwrap_or_default(),
                    resolved_by: resolved_by__.unwrap_or_default(),
                    silent: silent__,
                    choices: choices__.unwrap_or_default(),
                    source: source__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.sharkfin.v1.ResolveQuestionRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ResolveQuestionResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.message_id != 0 {
            len += 1;
        }
        if self.seq != 0 {
            len += 1;
        }
        if !self.channel.is_empty() {
            len += 1;
        }
        if !self.channel_uuid.is_empty() {
            len += 1;
        }
        if !self.summary.is_empty() {
            len += 1;
        }
        if !self.resolved_by.is_empty() {
            len += 1;
        }
        if self.silent {
            len += 1;
        }
        if !self.source.is_empty() {
            len += 1;
        }
        if self.response.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.sharkfin.v1.ResolveQuestionResponse", len)?;
        if self.message_id != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("message_id", ToString::to_string(&self.message_id).as_str())?;
        }
        if self.seq != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("seq", ToString::to_string(&self.seq).as_str())?;
        }
        if !self.channel.is_empty() {
            struct_ser.serialize_field("channel", &self.channel)?;
        }
        if !self.channel_uuid.is_empty() {
            struct_ser.serialize_field("channel_uuid", &self.channel_uuid)?;
        }
        if !self.summary.is_empty() {
            struct_ser.serialize_field("summary", &self.summary)?;
        }
        if !self.resolved_by.is_empty() {
            struct_ser.serialize_field("resolved_by", &self.resolved_by)?;
        }
        if self.silent {
            struct_ser.serialize_field("silent", &self.silent)?;
        }
        if !self.source.is_empty() {
            struct_ser.serialize_field("source", &self.source)?;
        }
        if let Some(v) = self.response.as_ref() {
            struct_ser.serialize_field("response", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ResolveQuestionResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "message_id",
            "messageId",
            "seq",
            "channel",
            "channel_uuid",
            "channelUuid",
            "summary",
            "resolved_by",
            "resolvedBy",
            "silent",
            "source",
            "response",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            MessageId,
            Seq,
            Channel,
            ChannelUuid,
            Summary,
            ResolvedBy,
            Silent,
            Source,
            Response,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "messageId" | "message_id" => Ok(GeneratedField::MessageId),
                            "seq" => Ok(GeneratedField::Seq),
                            "channel" => Ok(GeneratedField::Channel),
                            "channelUuid" | "channel_uuid" => Ok(GeneratedField::ChannelUuid),
                            "summary" => Ok(GeneratedField::Summary),
                            "resolvedBy" | "resolved_by" => Ok(GeneratedField::ResolvedBy),
                            "silent" => Ok(GeneratedField::Silent),
                            "source" => Ok(GeneratedField::Source),
                            "response" => Ok(GeneratedField::Response),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ResolveQuestionResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.sharkfin.v1.ResolveQuestionResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ResolveQuestionResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut message_id__ = None;
                let mut seq__ = None;
                let mut channel__ = None;
                let mut channel_uuid__ = None;
                let mut summary__ = None;
                let mut resolved_by__ = None;
                let mut silent__ = None;
                let mut source__ = None;
                let mut response__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::MessageId => {
                            if message_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("messageId"));
                            }
                            message_id__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Seq => {
                            if seq__.is_some() {
                                return Err(serde::de::Error::duplicate_field("seq"));
                            }
                            seq__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Channel => {
                            if channel__.is_some() {
                                return Err(serde::de::Error::duplicate_field("channel"));
                            }
                            channel__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ChannelUuid => {
                            if channel_uuid__.is_some() {
                                return Err(serde::de::Error::duplicate_field("channelUuid"));
                            }
                            channel_uuid__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Summary => {
                            if summary__.is_some() {
                                return Err(serde::de::Error::duplicate_field("summary"));
                            }
                            summary__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ResolvedBy => {
                            if resolved_by__.is_some() {
                                return Err(serde::de::Error::duplicate_field("resolvedBy"));
                            }
                            resolved_by__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Silent => {
                            if silent__.is_some() {
                                return Err(serde::de::Error::duplicate_field("silent"));
                            }
                            silent__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Source => {
                            if source__.is_some() {
                                return Err(serde::de::Error::duplicate_field("source"));
                            }
                            source__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Response => {
                            if response__.is_some() {
                                return Err(serde::de::Error::duplicate_field("response"));
                            }
                            response__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ResolveQuestionResponse {
                    message_id: message_id__.unwrap_or_default(),
                    seq: seq__.unwrap_or_default(),
                    channel: channel__.unwrap_or_default(),
                    channel_uuid: channel_uuid__.unwrap_or_default(),
                    summary: summary__.unwrap_or_default(),
                    resolved_by: resolved_by__.unwrap_or_default(),
                    silent: silent__.unwrap_or_default(),
                    source: source__.unwrap_or_default(),
                    response: response__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.sharkfin.v1.ResolveQuestionResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for SendMessageRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.body.is_empty() {
            len += 1;
        }
        if self.metadata.is_some() {
            len += 1;
        }
        if self.thread_id.is_some() {
            len += 1;
        }
        if !self.attachment_ids.is_empty() {
            len += 1;
        }
        if self.idempotency_key.is_some() {
            len += 1;
        }
        if self.mentions.is_some() {
            len += 1;
        }
        if !self.reply_to.is_empty() {
            len += 1;
        }
        if self.a2ui.is_some() {
            len += 1;
        }
        if !self.r#for.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.sharkfin.v1.SendMessageRequest", len)?;
        if !self.body.is_empty() {
            struct_ser.serialize_field("body", &self.body)?;
        }
        if let Some(v) = self.metadata.as_ref() {
            struct_ser.serialize_field("metadata", v)?;
        }
        if let Some(v) = self.thread_id.as_ref() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("thread_id", ToString::to_string(&v).as_str())?;
        }
        if !self.attachment_ids.is_empty() {
            struct_ser.serialize_field("attachment_ids", &self.attachment_ids)?;
        }
        if let Some(v) = self.idempotency_key.as_ref() {
            struct_ser.serialize_field("idempotency_key", v)?;
        }
        if let Some(v) = self.mentions.as_ref() {
            struct_ser.serialize_field("mentions", v)?;
        }
        if !self.reply_to.is_empty() {
            struct_ser.serialize_field("reply_to", &self.reply_to)?;
        }
        if let Some(v) = self.a2ui.as_ref() {
            struct_ser.serialize_field("a2ui", v)?;
        }
        if !self.r#for.is_empty() {
            struct_ser.serialize_field("for", &self.r#for)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for SendMessageRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "body",
            "metadata",
            "thread_id",
            "threadId",
            "attachment_ids",
            "attachmentIds",
            "idempotency_key",
            "idempotencyKey",
            "mentions",
            "reply_to",
            "replyTo",
            "a2ui",
            "for",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Body,
            Metadata,
            ThreadId,
            AttachmentIds,
            IdempotencyKey,
            Mentions,
            ReplyTo,
            A2ui,
            For,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "body" => Ok(GeneratedField::Body),
                            "metadata" => Ok(GeneratedField::Metadata),
                            "threadId" | "thread_id" => Ok(GeneratedField::ThreadId),
                            "attachmentIds" | "attachment_ids" => Ok(GeneratedField::AttachmentIds),
                            "idempotencyKey" | "idempotency_key" => Ok(GeneratedField::IdempotencyKey),
                            "mentions" => Ok(GeneratedField::Mentions),
                            "replyTo" | "reply_to" => Ok(GeneratedField::ReplyTo),
                            "a2ui" => Ok(GeneratedField::A2ui),
                            "for" => Ok(GeneratedField::For),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = SendMessageRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.sharkfin.v1.SendMessageRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<SendMessageRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut body__ = None;
                let mut metadata__ = None;
                let mut thread_id__ = None;
                let mut attachment_ids__ = None;
                let mut idempotency_key__ = None;
                let mut mentions__ = None;
                let mut reply_to__ = None;
                let mut a2ui__ = None;
                let mut r#for__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Body => {
                            if body__.is_some() {
                                return Err(serde::de::Error::duplicate_field("body"));
                            }
                            body__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Metadata => {
                            if metadata__.is_some() {
                                return Err(serde::de::Error::duplicate_field("metadata"));
                            }
                            metadata__ = map_.next_value()?;
                        }
                        GeneratedField::ThreadId => {
                            if thread_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("threadId"));
                            }
                            thread_id__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::AttachmentIds => {
                            if attachment_ids__.is_some() {
                                return Err(serde::de::Error::duplicate_field("attachmentIds"));
                            }
                            attachment_ids__ = Some(map_.next_value()?);
                        }
                        GeneratedField::IdempotencyKey => {
                            if idempotency_key__.is_some() {
                                return Err(serde::de::Error::duplicate_field("idempotencyKey"));
                            }
                            idempotency_key__ = map_.next_value()?;
                        }
                        GeneratedField::Mentions => {
                            if mentions__.is_some() {
                                return Err(serde::de::Error::duplicate_field("mentions"));
                            }
                            mentions__ = map_.next_value()?;
                        }
                        GeneratedField::ReplyTo => {
                            if reply_to__.is_some() {
                                return Err(serde::de::Error::duplicate_field("replyTo"));
                            }
                            reply_to__ = Some(map_.next_value()?);
                        }
                        GeneratedField::A2ui => {
                            if a2ui__.is_some() {
                                return Err(serde::de::Error::duplicate_field("a2ui"));
                            }
                            a2ui__ = map_.next_value()?;
                        }
                        GeneratedField::For => {
                            if r#for__.is_some() {
                                return Err(serde::de::Error::duplicate_field("for"));
                            }
                            r#for__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(SendMessageRequest {
                    body: body__.unwrap_or_default(),
                    metadata: metadata__,
                    thread_id: thread_id__,
                    attachment_ids: attachment_ids__.unwrap_or_default(),
                    idempotency_key: idempotency_key__,
                    mentions: mentions__,
                    reply_to: reply_to__.unwrap_or_default(),
                    a2ui: a2ui__,
                    r#for: r#for__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.sharkfin.v1.SendMessageRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for SendMessageResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.id != 0 {
            len += 1;
        }
        if self.seq != 0 {
            len += 1;
        }
        if !self.sent_at.is_empty() {
            len += 1;
        }
        if !self.channel.is_empty() {
            len += 1;
        }
        if !self.body.is_empty() {
            len += 1;
        }
        if self.metadata.is_some() {
            len += 1;
        }
        if !self.attachments.is_empty() {
            len += 1;
        }
        if !self.unresolved_mentions.is_empty() {
            len += 1;
        }
        if !self.unreadable_mentions.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.sharkfin.v1.SendMessageResponse", len)?;
        if self.id != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("id", ToString::to_string(&self.id).as_str())?;
        }
        if self.seq != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("seq", ToString::to_string(&self.seq).as_str())?;
        }
        if !self.sent_at.is_empty() {
            struct_ser.serialize_field("sent_at", &self.sent_at)?;
        }
        if !self.channel.is_empty() {
            struct_ser.serialize_field("channel", &self.channel)?;
        }
        if !self.body.is_empty() {
            struct_ser.serialize_field("body", &self.body)?;
        }
        if let Some(v) = self.metadata.as_ref() {
            struct_ser.serialize_field("metadata", v)?;
        }
        if !self.attachments.is_empty() {
            struct_ser.serialize_field("attachments", &self.attachments)?;
        }
        if !self.unresolved_mentions.is_empty() {
            struct_ser.serialize_field("unresolved_mentions", &self.unresolved_mentions)?;
        }
        if !self.unreadable_mentions.is_empty() {
            struct_ser.serialize_field("unreadable_mentions", &self.unreadable_mentions)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for SendMessageResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "seq",
            "sent_at",
            "sentAt",
            "channel",
            "body",
            "metadata",
            "attachments",
            "unresolved_mentions",
            "unresolvedMentions",
            "unreadable_mentions",
            "unreadableMentions",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            Seq,
            SentAt,
            Channel,
            Body,
            Metadata,
            Attachments,
            UnresolvedMentions,
            UnreadableMentions,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "id" => Ok(GeneratedField::Id),
                            "seq" => Ok(GeneratedField::Seq),
                            "sentAt" | "sent_at" => Ok(GeneratedField::SentAt),
                            "channel" => Ok(GeneratedField::Channel),
                            "body" => Ok(GeneratedField::Body),
                            "metadata" => Ok(GeneratedField::Metadata),
                            "attachments" => Ok(GeneratedField::Attachments),
                            "unresolvedMentions" | "unresolved_mentions" => Ok(GeneratedField::UnresolvedMentions),
                            "unreadableMentions" | "unreadable_mentions" => Ok(GeneratedField::UnreadableMentions),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = SendMessageResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.sharkfin.v1.SendMessageResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<SendMessageResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut seq__ = None;
                let mut sent_at__ = None;
                let mut channel__ = None;
                let mut body__ = None;
                let mut metadata__ = None;
                let mut attachments__ = None;
                let mut unresolved_mentions__ = None;
                let mut unreadable_mentions__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Seq => {
                            if seq__.is_some() {
                                return Err(serde::de::Error::duplicate_field("seq"));
                            }
                            seq__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::SentAt => {
                            if sent_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sentAt"));
                            }
                            sent_at__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Channel => {
                            if channel__.is_some() {
                                return Err(serde::de::Error::duplicate_field("channel"));
                            }
                            channel__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Body => {
                            if body__.is_some() {
                                return Err(serde::de::Error::duplicate_field("body"));
                            }
                            body__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Metadata => {
                            if metadata__.is_some() {
                                return Err(serde::de::Error::duplicate_field("metadata"));
                            }
                            metadata__ = map_.next_value()?;
                        }
                        GeneratedField::Attachments => {
                            if attachments__.is_some() {
                                return Err(serde::de::Error::duplicate_field("attachments"));
                            }
                            attachments__ = Some(map_.next_value()?);
                        }
                        GeneratedField::UnresolvedMentions => {
                            if unresolved_mentions__.is_some() {
                                return Err(serde::de::Error::duplicate_field("unresolvedMentions"));
                            }
                            unresolved_mentions__ = Some(map_.next_value()?);
                        }
                        GeneratedField::UnreadableMentions => {
                            if unreadable_mentions__.is_some() {
                                return Err(serde::de::Error::duplicate_field("unreadableMentions"));
                            }
                            unreadable_mentions__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(SendMessageResponse {
                    id: id__.unwrap_or_default(),
                    seq: seq__.unwrap_or_default(),
                    sent_at: sent_at__.unwrap_or_default(),
                    channel: channel__.unwrap_or_default(),
                    body: body__.unwrap_or_default(),
                    metadata: metadata__,
                    attachments: attachments__.unwrap_or_default(),
                    unresolved_mentions: unresolved_mentions__.unwrap_or_default(),
                    unreadable_mentions: unreadable_mentions__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.sharkfin.v1.SendMessageResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for SessionIdentity {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.id.is_empty() {
            len += 1;
        }
        if !self.username.is_empty() {
            len += 1;
        }
        if !self.display_name.is_empty() {
            len += 1;
        }
        if !self.r#type.is_empty() {
            len += 1;
        }
        if !self.role.is_empty() {
            len += 1;
        }
        if !self.groups.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.sharkfin.v1.SessionIdentity", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.username.is_empty() {
            struct_ser.serialize_field("username", &self.username)?;
        }
        if !self.display_name.is_empty() {
            struct_ser.serialize_field("display_name", &self.display_name)?;
        }
        if !self.r#type.is_empty() {
            struct_ser.serialize_field("type", &self.r#type)?;
        }
        if !self.role.is_empty() {
            struct_ser.serialize_field("role", &self.role)?;
        }
        if !self.groups.is_empty() {
            struct_ser.serialize_field("groups", &self.groups)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for SessionIdentity {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "username",
            "display_name",
            "displayName",
            "type",
            "role",
            "groups",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            Username,
            DisplayName,
            Type,
            Role,
            Groups,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "id" => Ok(GeneratedField::Id),
                            "username" => Ok(GeneratedField::Username),
                            "displayName" | "display_name" => Ok(GeneratedField::DisplayName),
                            "type" => Ok(GeneratedField::Type),
                            "role" => Ok(GeneratedField::Role),
                            "groups" => Ok(GeneratedField::Groups),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = SessionIdentity;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.sharkfin.v1.SessionIdentity")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<SessionIdentity, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut username__ = None;
                let mut display_name__ = None;
                let mut r#type__ = None;
                let mut role__ = None;
                let mut groups__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Username => {
                            if username__.is_some() {
                                return Err(serde::de::Error::duplicate_field("username"));
                            }
                            username__ = Some(map_.next_value()?);
                        }
                        GeneratedField::DisplayName => {
                            if display_name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("displayName"));
                            }
                            display_name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Type => {
                            if r#type__.is_some() {
                                return Err(serde::de::Error::duplicate_field("type"));
                            }
                            r#type__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Role => {
                            if role__.is_some() {
                                return Err(serde::de::Error::duplicate_field("role"));
                            }
                            role__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Groups => {
                            if groups__.is_some() {
                                return Err(serde::de::Error::duplicate_field("groups"));
                            }
                            groups__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(SessionIdentity {
                    id: id__.unwrap_or_default(),
                    username: username__.unwrap_or_default(),
                    display_name: display_name__.unwrap_or_default(),
                    r#type: r#type__.unwrap_or_default(),
                    role: role__.unwrap_or_default(),
                    groups: groups__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.sharkfin.v1.SessionIdentity", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for SetChannelDefaultRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.channel.is_empty() {
            len += 1;
        }
        if self.default.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.sharkfin.v1.SetChannelDefaultRequest", len)?;
        if !self.channel.is_empty() {
            struct_ser.serialize_field("channel", &self.channel)?;
        }
        if let Some(v) = self.default.as_ref() {
            struct_ser.serialize_field("default", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for SetChannelDefaultRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "channel",
            "default",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Channel,
            Default,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "channel" => Ok(GeneratedField::Channel),
                            "default" => Ok(GeneratedField::Default),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = SetChannelDefaultRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.sharkfin.v1.SetChannelDefaultRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<SetChannelDefaultRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut channel__ = None;
                let mut default__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Channel => {
                            if channel__.is_some() {
                                return Err(serde::de::Error::duplicate_field("channel"));
                            }
                            channel__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Default => {
                            if default__.is_some() {
                                return Err(serde::de::Error::duplicate_field("default"));
                            }
                            default__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(SetChannelDefaultRequest {
                    channel: channel__.unwrap_or_default(),
                    default: default__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.sharkfin.v1.SetChannelDefaultRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for SetChannelDefaultResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.uuid.is_empty() {
            len += 1;
        }
        if !self.name.is_empty() {
            len += 1;
        }
        if self.default.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.sharkfin.v1.SetChannelDefaultResponse", len)?;
        if !self.uuid.is_empty() {
            struct_ser.serialize_field("uuid", &self.uuid)?;
        }
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if let Some(v) = self.default.as_ref() {
            struct_ser.serialize_field("default", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for SetChannelDefaultResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "uuid",
            "name",
            "default",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Uuid,
            Name,
            Default,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "uuid" => Ok(GeneratedField::Uuid),
                            "name" => Ok(GeneratedField::Name),
                            "default" => Ok(GeneratedField::Default),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = SetChannelDefaultResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.sharkfin.v1.SetChannelDefaultResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<SetChannelDefaultResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut uuid__ = None;
                let mut name__ = None;
                let mut default__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Uuid => {
                            if uuid__.is_some() {
                                return Err(serde::de::Error::duplicate_field("uuid"));
                            }
                            uuid__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Default => {
                            if default__.is_some() {
                                return Err(serde::de::Error::duplicate_field("default"));
                            }
                            default__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(SetChannelDefaultResponse {
                    uuid: uuid__.unwrap_or_default(),
                    name: name__.unwrap_or_default(),
                    default: default__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.sharkfin.v1.SetChannelDefaultResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for SetChannelTeamRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.channel.is_empty() {
            len += 1;
        }
        if self.team.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.sharkfin.v1.SetChannelTeamRequest", len)?;
        if !self.channel.is_empty() {
            struct_ser.serialize_field("channel", &self.channel)?;
        }
        if let Some(v) = self.team.as_ref() {
            struct_ser.serialize_field("team", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for SetChannelTeamRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "channel",
            "team",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Channel,
            Team,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "channel" => Ok(GeneratedField::Channel),
                            "team" => Ok(GeneratedField::Team),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = SetChannelTeamRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.sharkfin.v1.SetChannelTeamRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<SetChannelTeamRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut channel__ = None;
                let mut team__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Channel => {
                            if channel__.is_some() {
                                return Err(serde::de::Error::duplicate_field("channel"));
                            }
                            channel__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Team => {
                            if team__.is_some() {
                                return Err(serde::de::Error::duplicate_field("team"));
                            }
                            team__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(SetChannelTeamRequest {
                    channel: channel__.unwrap_or_default(),
                    team: team__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.sharkfin.v1.SetChannelTeamRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for SetChannelTeamResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.uuid.is_empty() {
            len += 1;
        }
        if !self.name.is_empty() {
            len += 1;
        }
        if self.team.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.sharkfin.v1.SetChannelTeamResponse", len)?;
        if !self.uuid.is_empty() {
            struct_ser.serialize_field("uuid", &self.uuid)?;
        }
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if let Some(v) = self.team.as_ref() {
            struct_ser.serialize_field("team", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for SetChannelTeamResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "uuid",
            "name",
            "team",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Uuid,
            Name,
            Team,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "uuid" => Ok(GeneratedField::Uuid),
                            "name" => Ok(GeneratedField::Name),
                            "team" => Ok(GeneratedField::Team),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = SetChannelTeamResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.sharkfin.v1.SetChannelTeamResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<SetChannelTeamResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut uuid__ = None;
                let mut name__ = None;
                let mut team__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Uuid => {
                            if uuid__.is_some() {
                                return Err(serde::de::Error::duplicate_field("uuid"));
                            }
                            uuid__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Team => {
                            if team__.is_some() {
                                return Err(serde::de::Error::duplicate_field("team"));
                            }
                            team__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(SetChannelTeamResponse {
                    uuid: uuid__.unwrap_or_default(),
                    name: name__.unwrap_or_default(),
                    team: team__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.sharkfin.v1.SetChannelTeamResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for UploadAttachmentResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.attachment.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.sharkfin.v1.UploadAttachmentResponse", len)?;
        if let Some(v) = self.attachment.as_ref() {
            struct_ser.serialize_field("attachment", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for UploadAttachmentResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "attachment",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Attachment,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "attachment" => Ok(GeneratedField::Attachment),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = UploadAttachmentResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.sharkfin.v1.UploadAttachmentResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<UploadAttachmentResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut attachment__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Attachment => {
                            if attachment__.is_some() {
                                return Err(serde::de::Error::duplicate_field("attachment"));
                            }
                            attachment__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(UploadAttachmentResponse {
                    attachment: attachment__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.sharkfin.v1.UploadAttachmentResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for WakeEvent {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.event.is_empty() {
            len += 1;
        }
        if !self.target.is_empty() {
            len += 1;
        }
        if !self.target_id.is_empty() {
            len += 1;
        }
        if !self.target_type.is_empty() {
            len += 1;
        }
        if self.resolved_handle.is_some() {
            len += 1;
        }
        if !self.from.is_empty() {
            len += 1;
        }
        if !self.from_type.is_empty() {
            len += 1;
        }
        if !self.channel.is_empty() {
            len += 1;
        }
        if !self.channel_uuid.is_empty() {
            len += 1;
        }
        if !self.channel_type.is_empty() {
            len += 1;
        }
        if self.seq != 0 {
            len += 1;
        }
        if self.message_id != 0 {
            len += 1;
        }
        if !self.body.is_empty() {
            len += 1;
        }
        if !self.sent_at.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.sharkfin.v1.WakeEvent", len)?;
        if !self.event.is_empty() {
            struct_ser.serialize_field("event", &self.event)?;
        }
        if !self.target.is_empty() {
            struct_ser.serialize_field("target", &self.target)?;
        }
        if !self.target_id.is_empty() {
            struct_ser.serialize_field("target_id", &self.target_id)?;
        }
        if !self.target_type.is_empty() {
            struct_ser.serialize_field("target_type", &self.target_type)?;
        }
        if let Some(v) = self.resolved_handle.as_ref() {
            struct_ser.serialize_field("resolved_handle", v)?;
        }
        if !self.from.is_empty() {
            struct_ser.serialize_field("from", &self.from)?;
        }
        if !self.from_type.is_empty() {
            struct_ser.serialize_field("from_type", &self.from_type)?;
        }
        if !self.channel.is_empty() {
            struct_ser.serialize_field("channel", &self.channel)?;
        }
        if !self.channel_uuid.is_empty() {
            struct_ser.serialize_field("channel_uuid", &self.channel_uuid)?;
        }
        if !self.channel_type.is_empty() {
            struct_ser.serialize_field("channel_type", &self.channel_type)?;
        }
        if self.seq != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("seq", ToString::to_string(&self.seq).as_str())?;
        }
        if self.message_id != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("message_id", ToString::to_string(&self.message_id).as_str())?;
        }
        if !self.body.is_empty() {
            struct_ser.serialize_field("body", &self.body)?;
        }
        if !self.sent_at.is_empty() {
            struct_ser.serialize_field("sent_at", &self.sent_at)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for WakeEvent {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "event",
            "target",
            "target_id",
            "targetId",
            "target_type",
            "targetType",
            "resolved_handle",
            "resolvedHandle",
            "from",
            "from_type",
            "fromType",
            "channel",
            "channel_uuid",
            "channelUuid",
            "channel_type",
            "channelType",
            "seq",
            "message_id",
            "messageId",
            "body",
            "sent_at",
            "sentAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Event,
            Target,
            TargetId,
            TargetType,
            ResolvedHandle,
            From,
            FromType,
            Channel,
            ChannelUuid,
            ChannelType,
            Seq,
            MessageId,
            Body,
            SentAt,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "event" => Ok(GeneratedField::Event),
                            "target" => Ok(GeneratedField::Target),
                            "targetId" | "target_id" => Ok(GeneratedField::TargetId),
                            "targetType" | "target_type" => Ok(GeneratedField::TargetType),
                            "resolvedHandle" | "resolved_handle" => Ok(GeneratedField::ResolvedHandle),
                            "from" => Ok(GeneratedField::From),
                            "fromType" | "from_type" => Ok(GeneratedField::FromType),
                            "channel" => Ok(GeneratedField::Channel),
                            "channelUuid" | "channel_uuid" => Ok(GeneratedField::ChannelUuid),
                            "channelType" | "channel_type" => Ok(GeneratedField::ChannelType),
                            "seq" => Ok(GeneratedField::Seq),
                            "messageId" | "message_id" => Ok(GeneratedField::MessageId),
                            "body" => Ok(GeneratedField::Body),
                            "sentAt" | "sent_at" => Ok(GeneratedField::SentAt),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = WakeEvent;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.sharkfin.v1.WakeEvent")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<WakeEvent, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut event__ = None;
                let mut target__ = None;
                let mut target_id__ = None;
                let mut target_type__ = None;
                let mut resolved_handle__ = None;
                let mut from__ = None;
                let mut from_type__ = None;
                let mut channel__ = None;
                let mut channel_uuid__ = None;
                let mut channel_type__ = None;
                let mut seq__ = None;
                let mut message_id__ = None;
                let mut body__ = None;
                let mut sent_at__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Event => {
                            if event__.is_some() {
                                return Err(serde::de::Error::duplicate_field("event"));
                            }
                            event__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Target => {
                            if target__.is_some() {
                                return Err(serde::de::Error::duplicate_field("target"));
                            }
                            target__ = Some(map_.next_value()?);
                        }
                        GeneratedField::TargetId => {
                            if target_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("targetId"));
                            }
                            target_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::TargetType => {
                            if target_type__.is_some() {
                                return Err(serde::de::Error::duplicate_field("targetType"));
                            }
                            target_type__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ResolvedHandle => {
                            if resolved_handle__.is_some() {
                                return Err(serde::de::Error::duplicate_field("resolvedHandle"));
                            }
                            resolved_handle__ = map_.next_value()?;
                        }
                        GeneratedField::From => {
                            if from__.is_some() {
                                return Err(serde::de::Error::duplicate_field("from"));
                            }
                            from__ = Some(map_.next_value()?);
                        }
                        GeneratedField::FromType => {
                            if from_type__.is_some() {
                                return Err(serde::de::Error::duplicate_field("fromType"));
                            }
                            from_type__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Channel => {
                            if channel__.is_some() {
                                return Err(serde::de::Error::duplicate_field("channel"));
                            }
                            channel__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ChannelUuid => {
                            if channel_uuid__.is_some() {
                                return Err(serde::de::Error::duplicate_field("channelUuid"));
                            }
                            channel_uuid__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ChannelType => {
                            if channel_type__.is_some() {
                                return Err(serde::de::Error::duplicate_field("channelType"));
                            }
                            channel_type__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Seq => {
                            if seq__.is_some() {
                                return Err(serde::de::Error::duplicate_field("seq"));
                            }
                            seq__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::MessageId => {
                            if message_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("messageId"));
                            }
                            message_id__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Body => {
                            if body__.is_some() {
                                return Err(serde::de::Error::duplicate_field("body"));
                            }
                            body__ = Some(map_.next_value()?);
                        }
                        GeneratedField::SentAt => {
                            if sent_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sentAt"));
                            }
                            sent_at__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(WakeEvent {
                    event: event__.unwrap_or_default(),
                    target: target__.unwrap_or_default(),
                    target_id: target_id__.unwrap_or_default(),
                    target_type: target_type__.unwrap_or_default(),
                    resolved_handle: resolved_handle__,
                    from: from__.unwrap_or_default(),
                    from_type: from_type__.unwrap_or_default(),
                    channel: channel__.unwrap_or_default(),
                    channel_uuid: channel_uuid__.unwrap_or_default(),
                    channel_type: channel_type__.unwrap_or_default(),
                    seq: seq__.unwrap_or_default(),
                    message_id: message_id__.unwrap_or_default(),
                    body: body__.unwrap_or_default(),
                    sent_at: sent_at__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.sharkfin.v1.WakeEvent", FIELDS, GeneratedVisitor)
    }
}
