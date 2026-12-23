<?php

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::create('categories', function (Blueprint $table): void {
            $table->id();
            $table->foreignId('parent_id')->nullable()->index()->constrained('categories')->nullOnDelete();
            $table->string('name')->index();
            $table->string('slug')->unique();
            $table->string('color', 32)->nullable();
            $table->string('icon')->nullable();
            $table->string('image')->nullable();
            $table->json('page')->nullable();
            $table->integer('position')->default(0);
            $table->timestamps();
        });
    }
};
