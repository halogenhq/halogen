<?php

declare(strict_types=1);

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::create('terms', function (Blueprint $table) {
            $table->id();
            $table->foreignId('main_id')->nullable();
            $table->string('name');
            $table->json('summary')->nullable();
            $table->json('body')->nullable();
            $table->boolean('is_featured')->default(false);
            $table->timestamps();
        });
    }
};
