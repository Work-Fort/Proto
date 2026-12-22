// @generated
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
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Uuid,
            Name,
            Public,
            Team,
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
                            "public" => Ok(GeneratedField::Public),
                            "team" => Ok(GeneratedField::Team),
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
