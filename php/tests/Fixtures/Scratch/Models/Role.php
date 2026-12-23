<?php

namespace App\Models;

enum Role: string
{
    case Reader = 'reader';
    case ChiefEditor = 'chief-editor';
}
