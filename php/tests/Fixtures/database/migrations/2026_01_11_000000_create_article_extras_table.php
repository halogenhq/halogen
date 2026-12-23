<?php

declare(strict_types=1);

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::create('article_extras', function (Blueprint $table) {
            $table->id();
            $table->foreignId('article_id');
            $table->string('kind');
            $table->string('value');
        });
    }
};
