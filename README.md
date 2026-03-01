SEG 580S – Software Engineering Deep Learning Systems 

Assignment 1: Question Answering System 

Author: Khanyisile Kondlo 

Student Number: 215133617 

Date: 01 March 2026 

 

1. Introduction 

1.1 Problem Statement 

The objective of this assignment was to design and implement a Question Answering (Q&A) system in Rust capable of reading document content and responding to natural language questions about that content. 

The system simulates the core components of a machine learning pipeline including document processing, tokenization, model logic, and inference. 

1.2 Motivation 

Automated question answering systems are essential in document analysis, enterprise search, and knowledge extraction systems. This project demonstrates how such a system can be structured using Rust, focusing on system design and modular architecture. 

1.3 Overview of Approach 

The system was implemented with the following pipeline: 

Load document text from file 

Preprocess and tokenize text 

Implement a simple Q&A model 

Execute inference via command-line interface 

 

2. Implementation 

2.1 System Architecture 

The project is organized into modular components: 

docx_loader.rs – Responsible for loading document content 

tokenizer.rs – Handles tokenization and preprocessing 

model.rs – Implements Q&A logic 

main.rs – Orchestrates full pipeline execution 

Architecture Flow 

Document File → Text Loader → Tokenizer → Q&A Model → CLI Output 

============================== 

Word Document Q&A System 

============================== 

 Document Loaded Successfully. 

 Question: What is the date of the graduation? 

Answer: 15 December 2024 

------------------------------ 

Question: How many meetings did HDC hold in 2024? 

Answer: 12 

------------------------------ 

All questions answered successfully.  
