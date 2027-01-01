<?php

declare(strict_types=1);

use Halogen\Signature\Tests\TestCase;
use Illuminate\Database\Migrations\Migration;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::create('halogen_signatures', TestCase::table('morphs'));
    }
};
