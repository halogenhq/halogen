<?php

declare(strict_types=1);

namespace Halogen\Form;

/** The rules whose message `validationMessage()` replaces, by Laravel's names. A length, a number and a list share their bounds' names. */
enum RuleKind: string
{
    case Required = 'required';
    case Unique = 'unique';
    case Exists = 'exists';
    case Min = 'min';
    case Max = 'max';
    case Regex = 'regex';
    case NotRegex = 'not_regex';
    case Alpha = 'alpha';
    case AlphaNum = 'alpha_num';
    case AlphaDash = 'alpha_dash';
    case Ascii = 'ascii';
    case StartsWith = 'starts_with';
    case EndsWith = 'ends_with';
    case DoesntStartWith = 'doesnt_start_with';
    case DoesntEndWith = 'doesnt_end_with';
    case Uuid = 'uuid';
    case Ulid = 'ulid';
    case MacAddress = 'mac_address';
    case Ip = 'ip';
    case Ipv4 = 'ipv4';
    case Ipv6 = 'ipv6';
    case Json = 'json';
    case HexColor = 'hex_color';
    case Email = 'email';
    case Url = 'url';
    case Numeric = 'numeric';
    case Integer = 'integer';
    case MultipleOf = 'multiple_of';
    case OneOf = 'in';
    case NotOneOf = 'not_in';
    case Distinct = 'distinct';
    case Confirmed = 'confirmed';
    case Same = 'same';
    case Different = 'different';
    case Prohibited = 'prohibited';
    case ProhibitedIf = 'prohibited_if';
    case ProhibitedUnless = 'prohibited_unless';
    case Prohibits = 'prohibits';
    case Gt = 'gt';
    case Gte = 'gte';
    case Lt = 'lt';
    case Lte = 'lte';
    case After = 'after';
    case AfterOrEqual = 'after_or_equal';
    case Before = 'before';
    case BeforeOrEqual = 'before_or_equal';
    case CurrentPassword = 'current_password';
}
