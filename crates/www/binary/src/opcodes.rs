//! # HTIP v1 Opcodes
//!
//! The 11 operations that define the entire web rendering protocol.

use serde::{Deserialize, Serialize};

use crate::codec::{BinaryDecoder, BinaryEncoder};
use crate::Result;

/// HTIP v1 Opcode (11 total - locked forever)
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OpcodeV1 {
    TemplateDef = 0x01,
    Instantiate = 0x02,
    PatchText = 0x03,
    PatchAttr = 0x04,
    PatchClassToggle = 0x05,
    AttachEvent = 0x06,
    RemoveNode = 0x07,
    BatchStart = 0x08,
    BatchCommit = 0x09,
    SetProperty = 0x0A,
    AppendChild = 0x0B,
}

impl OpcodeV1 {
    pub fn from_u8(byte: u8) -> Option<Self> {
        match byte {
            0x01 => Some(OpcodeV1::TemplateDef),
            0x02 => Some(OpcodeV1::Instantiate),
            0x03 => Some(OpcodeV1::PatchText),
            0x04 => Some(OpcodeV1::PatchAttr),
            0x05 => Some(OpcodeV1::PatchClassToggle),
            0x06 => Some(OpcodeV1::AttachEvent),
            0x07 => Some(OpcodeV1::RemoveNode),
            0x08 => Some(OpcodeV1::BatchStart),
            0x09 => Some(OpcodeV1::BatchCommit),
            0x0A => Some(OpcodeV1::SetProperty),
            0x0B => Some(OpcodeV1::AppendChild),
            _ => None,
        }
    }

    pub fn to_u8(self) -> u8 { self as u8 }
}


#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TemplateDef {
    pub id: u16,
    pub html_string_id: u32,
    pub bindings: Vec<Binding>,
}

impl TemplateDef {
    pub fn encode(&self, encoder: &mut BinaryEncoder) {
        encoder.write_u16(self.id);
        encoder.write_u32(self.html_string_id);
        encoder.write_u32(self.bindings.len() as u32);
        for binding in &self.bindings { binding.encode(encoder); }
    }

    pub fn decode(decoder: &mut BinaryDecoder) -> Result<Self> {
        let id = decoder.read_u16()?;
        let html_string_id = decoder.read_u32()?;
        let count = decoder.read_u32()? as usize;
        let mut bindings = Vec::with_capacity(count);
        for _ in 0..count { bindings.push(Binding::decode(decoder)?); }
        Ok(Self { id, html_string_id, bindings })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Binding {
    pub slot_id: u16,
    pub binding_type: BindingType,
    pub path: Vec<u8>,
}

impl Binding {
    pub fn encode(&self, encoder: &mut BinaryEncoder) {
        encoder.write_u16(self.slot_id);
        self.binding_type.encode(encoder);
        encoder.write_u8_array(&self.path);
    }

    pub fn decode(decoder: &mut BinaryDecoder) -> Result<Self> {
        Ok(Self {
            slot_id: decoder.read_u16()?,
            binding_type: BindingType::decode(decoder)?,
            path: decoder.read_u8_array()?,
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum BindingType {
    Text,
    Attribute { attr_name_id: u32 },
    Property { prop_name_id: u32 },
    Event { event_type_id: u32 },
    Class,
}

impl BindingType {
    pub fn encode(&self, encoder: &mut BinaryEncoder) {
        match self {
            BindingType::Text => encoder.write_u8(0),
            BindingType::Attribute { attr_name_id } => { encoder.write_u8(1); encoder.write_u32(*attr_name_id); }
            BindingType::Property { prop_name_id } => { encoder.write_u8(2); encoder.write_u32(*prop_name_id); }
            BindingType::Event { event_type_id } => { encoder.write_u8(3); encoder.write_u32(*event_type_id); }
            BindingType::Class => encoder.write_u8(4),
        }
    }

    pub fn decode(decoder: &mut BinaryDecoder) -> Result<Self> {
        match decoder.read_u8()? {
            0 => Ok(BindingType::Text),
            1 => Ok(BindingType::Attribute { attr_name_id: decoder.read_u32()? }),
            2 => Ok(BindingType::Property { prop_name_id: decoder.read_u32()? }),
            3 => Ok(BindingType::Event { event_type_id: decoder.read_u32()? }),
            4 => Ok(BindingType::Class),
            v => Err(crate::DxBinaryError::InvalidOpcode(v)),
        }
    }
}


#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Instantiate { pub instance_id: u32, pub template_id: u16, pub parent_id: u32 }

impl Instantiate {
    pub fn encode(&self, e: &mut BinaryEncoder) { e.write_u32(self.instance_id); e.write_u16(self.template_id); e.write_u32(self.parent_id); }
    pub fn decode(d: &mut BinaryDecoder) -> Result<Self> { Ok(Self { instance_id: d.read_u32()?, template_id: d.read_u16()?, parent_id: d.read_u32()? }) }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PatchText { pub instance_id: u32, pub slot_id: u16, pub string_id: u32 }

impl PatchText {
    pub fn encode(&self, e: &mut BinaryEncoder) { e.write_u32(self.instance_id); e.write_u16(self.slot_id); e.write_u32(self.string_id); }
    pub fn decode(d: &mut BinaryDecoder) -> Result<Self> { Ok(Self { instance_id: d.read_u32()?, slot_id: d.read_u16()?, string_id: d.read_u32()? }) }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PatchAttr { pub instance_id: u32, pub slot_id: u16, pub attr_name_id: u32, pub value_id: u32 }

impl PatchAttr {
    pub fn encode(&self, e: &mut BinaryEncoder) { e.write_u32(self.instance_id); e.write_u16(self.slot_id); e.write_u32(self.attr_name_id); e.write_u32(self.value_id); }
    pub fn decode(d: &mut BinaryDecoder) -> Result<Self> { Ok(Self { instance_id: d.read_u32()?, slot_id: d.read_u16()?, attr_name_id: d.read_u32()?, value_id: d.read_u32()? }) }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PatchClassToggle { pub instance_id: u32, pub class_name_id: u32, pub enabled: bool }

impl PatchClassToggle {
    pub fn encode(&self, e: &mut BinaryEncoder) { e.write_u32(self.instance_id); e.write_u32(self.class_name_id); e.write_bool(self.enabled); }
    pub fn decode(d: &mut BinaryDecoder) -> Result<Self> { Ok(Self { instance_id: d.read_u32()?, class_name_id: d.read_u32()?, enabled: d.read_bool()? }) }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AttachEvent { pub instance_id: u32, pub event_type_id: u32, pub handler_id: u32 }

impl AttachEvent {
    pub fn encode(&self, e: &mut BinaryEncoder) { e.write_u32(self.instance_id); e.write_u32(self.event_type_id); e.write_u32(self.handler_id); }
    pub fn decode(d: &mut BinaryDecoder) -> Result<Self> { Ok(Self { instance_id: d.read_u32()?, event_type_id: d.read_u32()?, handler_id: d.read_u32()? }) }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RemoveNode { pub instance_id: u32 }

impl RemoveNode {
    pub fn encode(&self, e: &mut BinaryEncoder) { e.write_u32(self.instance_id); }
    pub fn decode(d: &mut BinaryDecoder) -> Result<Self> { Ok(Self { instance_id: d.read_u32()? }) }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchStart { pub batch_id: u32 }

impl BatchStart {
    pub fn encode(&self, e: &mut BinaryEncoder) { e.write_u32(self.batch_id); }
    pub fn decode(d: &mut BinaryDecoder) -> Result<Self> { Ok(Self { batch_id: d.read_u32()? }) }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchCommit { pub batch_id: u32 }

impl BatchCommit {
    pub fn encode(&self, e: &mut BinaryEncoder) { e.write_u32(self.batch_id); }
    pub fn decode(d: &mut BinaryDecoder) -> Result<Self> { Ok(Self { batch_id: d.read_u32()? }) }
}


#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SetProperty { pub instance_id: u32, pub prop_name_id: u32, pub value: PropertyValue }

impl SetProperty {
    pub fn encode(&self, e: &mut BinaryEncoder) { e.write_u32(self.instance_id); e.write_u32(self.prop_name_id); self.value.encode(e); }
    pub fn decode(d: &mut BinaryDecoder) -> Result<Self> { Ok(Self { instance_id: d.read_u32()?, prop_name_id: d.read_u32()?, value: PropertyValue::decode(d)? }) }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PropertyValue { String(u32), Number(f64), Boolean(bool), Null }

impl PropertyValue {
    pub fn encode(&self, e: &mut BinaryEncoder) {
        match self {
            PropertyValue::String(id) => { e.write_u8(0); e.write_u32(*id); }
            PropertyValue::Number(n) => { e.write_u8(1); e.write_f64(*n); }
            PropertyValue::Boolean(b) => { e.write_u8(2); e.write_bool(*b); }
            PropertyValue::Null => e.write_u8(3),
        }
    }
    pub fn decode(d: &mut BinaryDecoder) -> Result<Self> {
        match d.read_u8()? {
            0 => Ok(PropertyValue::String(d.read_u32()?)),
            1 => Ok(PropertyValue::Number(d.read_f64()?)),
            2 => Ok(PropertyValue::Boolean(d.read_bool()?)),
            3 => Ok(PropertyValue::Null),
            v => Err(crate::DxBinaryError::InvalidOpcode(v)),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppendChild { pub parent_id: u32, pub child_id: u32 }

impl AppendChild {
    pub fn encode(&self, e: &mut BinaryEncoder) { e.write_u32(self.parent_id); e.write_u32(self.child_id); }
    pub fn decode(d: &mut BinaryDecoder) -> Result<Self> { Ok(Self { parent_id: d.read_u32()?, child_id: d.read_u32()? }) }
}


#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Operation {
    TemplateDef(TemplateDef),
    Instantiate(Instantiate),
    PatchText(PatchText),
    PatchAttr(PatchAttr),
    PatchClassToggle(PatchClassToggle),
    AttachEvent(AttachEvent),
    RemoveNode(RemoveNode),
    BatchStart(BatchStart),
    BatchCommit(BatchCommit),
    SetProperty(SetProperty),
    AppendChild(AppendChild),
}

impl Operation {
    pub fn opcode(&self) -> OpcodeV1 {
        match self {
            Operation::TemplateDef(_) => OpcodeV1::TemplateDef,
            Operation::Instantiate(_) => OpcodeV1::Instantiate,
            Operation::PatchText(_) => OpcodeV1::PatchText,
            Operation::PatchAttr(_) => OpcodeV1::PatchAttr,
            Operation::PatchClassToggle(_) => OpcodeV1::PatchClassToggle,
            Operation::AttachEvent(_) => OpcodeV1::AttachEvent,
            Operation::RemoveNode(_) => OpcodeV1::RemoveNode,
            Operation::BatchStart(_) => OpcodeV1::BatchStart,
            Operation::BatchCommit(_) => OpcodeV1::BatchCommit,
            Operation::SetProperty(_) => OpcodeV1::SetProperty,
            Operation::AppendChild(_) => OpcodeV1::AppendChild,
        }
    }

    pub fn encode(&self, e: &mut BinaryEncoder) {
        e.write_u8(self.opcode().to_u8());
        match self {
            Operation::TemplateDef(op) => op.encode(e),
            Operation::Instantiate(op) => op.encode(e),
            Operation::PatchText(op) => op.encode(e),
            Operation::PatchAttr(op) => op.encode(e),
            Operation::PatchClassToggle(op) => op.encode(e),
            Operation::AttachEvent(op) => op.encode(e),
            Operation::RemoveNode(op) => op.encode(e),
            Operation::BatchStart(op) => op.encode(e),
            Operation::BatchCommit(op) => op.encode(e),
            Operation::SetProperty(op) => op.encode(e),
            Operation::AppendChild(op) => op.encode(e),
        }
    }

    pub fn decode(d: &mut BinaryDecoder) -> Result<Self> {
        match OpcodeV1::from_u8(d.read_u8()?) {
            Some(OpcodeV1::TemplateDef) => Ok(Operation::TemplateDef(TemplateDef::decode(d)?)),
            Some(OpcodeV1::Instantiate) => Ok(Operation::Instantiate(Instantiate::decode(d)?)),
            Some(OpcodeV1::PatchText) => Ok(Operation::PatchText(PatchText::decode(d)?)),
            Some(OpcodeV1::PatchAttr) => Ok(Operation::PatchAttr(PatchAttr::decode(d)?)),
            Some(OpcodeV1::PatchClassToggle) => Ok(Operation::PatchClassToggle(PatchClassToggle::decode(d)?)),
            Some(OpcodeV1::AttachEvent) => Ok(Operation::AttachEvent(AttachEvent::decode(d)?)),
            Some(OpcodeV1::RemoveNode) => Ok(Operation::RemoveNode(RemoveNode::decode(d)?)),
            Some(OpcodeV1::BatchStart) => Ok(Operation::BatchStart(BatchStart::decode(d)?)),
            Some(OpcodeV1::BatchCommit) => Ok(Operation::BatchCommit(BatchCommit::decode(d)?)),
            Some(OpcodeV1::SetProperty) => Ok(Operation::SetProperty(SetProperty::decode(d)?)),
            Some(OpcodeV1::AppendChild) => Ok(Operation::AppendChild(AppendChild::decode(d)?)),
            None => Err(crate::DxBinaryError::InvalidOpcode(0)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_opcode_conversion() {
        for i in 0x01u8..=0x0Bu8 {
            let opcode = OpcodeV1::from_u8(i).unwrap();
            assert_eq!(opcode.to_u8(), i);
        }
    }

    #[test]
    fn test_opcode_size() { assert_eq!(std::mem::size_of::<OpcodeV1>(), 1); }

    #[test]
    fn test_invalid_opcode() {
        assert!(OpcodeV1::from_u8(0x00).is_none());
        assert!(OpcodeV1::from_u8(0xFF).is_none());
    }
}
