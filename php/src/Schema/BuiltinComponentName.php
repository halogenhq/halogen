<?php

declare(strict_types=1);

namespace Halogen\Schema;

enum BuiltinComponentName: string
{
    case TextInput = 'TextInput';
    case Textarea = 'Textarea';
    case Select = 'Select';
    case Toggle = 'Toggle';
    case DateTimePicker = 'DateTimePicker';
    case Checkbox = 'Checkbox';
    case Radio = 'Radio';
    case Hidden = 'Hidden';
    case TextEntry = 'TextEntry';
    case Section = 'Section';
    case Grid = 'Grid';
    case ToggleButtons = 'ToggleButtons';
    case TagsInput = 'TagsInput';
    case KeyValue = 'KeyValue';
    case ColorPicker = 'ColorPicker';
    case IconPicker = 'IconPicker';
    case PhoneInput = 'PhoneInput';
    case TimePicker = 'TimePicker';
    case CheckboxList = 'CheckboxList';
    case Fieldset = 'Fieldset';
    case Group = 'Group';
    case Callout = 'Callout';
    case Tabs = 'Tabs';
    case Tab = 'Tab';
    case Wizard = 'Wizard';
    case Step = 'Step';
    case FileUpload = 'FileUpload';
    case IconEntry = 'IconEntry';
    case KeyValueEntry = 'KeyValueEntry';
    case ImageEntry = 'ImageEntry';
    case RepeatableEntry = 'RepeatableEntry';
    case RichEditor = 'RichEditor';
    case MarkdownEditor = 'MarkdownEditor';
    case Repeater = 'Repeater';
    case Builder = 'Builder';
    case Actions = 'Actions';
    case DateRangePicker = 'DateRangePicker';
    case Slider = 'Slider';
    case CodeEditor = 'CodeEditor';
    case Flex = 'Flex';
    case FusedGroup = 'FusedGroup';
    case EmptyState = 'EmptyState';
    case AiAccess = 'AiAccess';
    case Text = 'Text';
    case Icon = 'Icon';
    case Image = 'Image';
    case UnorderedList = 'UnorderedList';
    case TreeSelect = 'TreeSelect';
    case ColorEntry = 'ColorEntry';
    case CodeEntry = 'CodeEntry';
    case OneTimeCodeInput = 'OneTimeCodeInput';
    case ProgressEntry = 'ProgressEntry';
    case SparklineEntry = 'SparklineEntry';
    case FileEntry = 'FileEntry';
}
