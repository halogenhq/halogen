<?php

declare(strict_types=1);

namespace Halogen\Schema;

enum Autocomplete: string
{
    case Off = 'off';
    case On = 'on';
    case Name = 'name';
    case HonorificPrefix = 'honorific-prefix';
    case GivenName = 'given-name';
    case AdditionalName = 'additional-name';
    case FamilyName = 'family-name';
    case HonorificSuffix = 'honorific-suffix';
    case Nickname = 'nickname';
    case Email = 'email';
    case Username = 'username';
    case NewPassword = 'new-password';
    case CurrentPassword = 'current-password';
    case OneTimeCode = 'one-time-code';
    case OrganizationTitle = 'organization-title';
    case Organization = 'organization';
    case StreetAddress = 'street-address';
    case AddressLine1 = 'address-line1';
    case AddressLine2 = 'address-line2';
    case AddressLine3 = 'address-line3';
    case AddressLevel4 = 'address-level4';
    case AddressLevel3 = 'address-level3';
    case AddressLevel2 = 'address-level2';
    case AddressLevel1 = 'address-level1';
    case Country = 'country';
    case CountryName = 'country-name';
    case PostalCode = 'postal-code';
    case CcName = 'cc-name';
    case CcNumber = 'cc-number';
    case CcExp = 'cc-exp';
    case CcCsc = 'cc-csc';
    case TransactionCurrency = 'transaction-currency';
    case TransactionAmount = 'transaction-amount';
    case Language = 'language';
    case Bday = 'bday';
    case Sex = 'sex';
    case Tel = 'tel';
    case TelNational = 'tel-national';
    case Url = 'url';
    case Photo = 'photo';
}
