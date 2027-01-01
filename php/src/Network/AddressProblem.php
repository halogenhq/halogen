<?php

declare(strict_types=1);

namespace Halogen\Network;

/** Why `PublicNetwork` refuses an address. */
enum AddressProblem
{
    /** It isn't a URL with a plain host name, such as `shop.example`, or an IP address. */
    case NotUrl;

    case NotHttps;

    /** It holds a user name or a password. */
    case UserInfo;

    /** The host is a private, local or reserved address, resolves to one, or is written as a number. */
    case NotPublic;
}
