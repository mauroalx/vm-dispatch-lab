
/usr/local/claude/projects/mauro-site/.temp/vm-lab/target/release/single: formato do arquivo elf64-x86-64


Desmontagem da seção .text:

0000000000024bd0 <_ZN6single8baseline2Vm3run17h2f0772cf4bca6649E+0x320>:
   24bd0:	8d 15 02 26 03 00    	lea    edx,[rip+0x32602]        # 571d8 <anon.5e37b2a355f3f40f4a08b3a945a506d5.149.llvm.4687050193203398573+0xa18>
   24bd6:	48 89 c7             	mov    rdi,rax
   24bd9:	ff 15 a9 38 03 00    	call   QWORD PTR [rip+0x338a9]        # 58488 <_DYNAMIC+0x240>
   24bdf:	48 8d 15 9a 26 03 00 	lea    rdx,[rip+0x3269a]        # 57280 <anon.5e37b2a355f3f40f4a08b3a945a506d5.149.llvm.4687050193203398573+0xac0>
   24be6:	48 89 c7             	mov    rdi,rax
   24be9:	ff 15 99 38 03 00    	call   QWORD PTR [rip+0x33899]        # 58488 <_DYNAMIC+0x240>
   24bef:	48 8d 15 9a 25 03 00 	lea    rdx,[rip+0x3259a]        # 57190 <anon.5e37b2a355f3f40f4a08b3a945a506d5.149.llvm.4687050193203398573+0x9d0>
   24bf6:	48 89 c7             	mov    rdi,rax
   24bf9:	ff 15 89 38 03 00    	call   QWORD PTR [rip+0x33889]        # 58488 <_DYNAMIC+0x240>
   24bff:	48 8d 3d 02 26 03 00 	lea    rdi,[rip+0x32602]        # 57208 <anon.5e37b2a355f3f40f4a08b3a945a506d5.149.llvm.4687050193203398573+0xa48>
   24c06:	ff 15 0c 3a 03 00    	call   QWORD PTR [rip+0x33a0c]        # 58618 <_DYNAMIC+0x3d0>
   24c0c:	48 8d 15 35 25 03 00 	lea    rdx,[rip+0x32535]        # 57148 <anon.5e37b2a355f3f40f4a08b3a945a506d5.149.llvm.4687050193203398573+0x988>
   24c13:	48 89 c7             	mov    rdi,rax
   24c16:	ff 15 6c 38 03 00    	call   QWORD PTR [rip+0x3386c]        # 58488 <_DYNAMIC+0x240>
   24c1c:	48 8d 15 85 25 03 00 	lea    rdx,[rip+0x32585]        # 571a8 <anon.5e37b2a355f3f40f4a08b3a945a506d5.149.llvm.4687050193203398573+0x9e8>
   24c23:	4c 89 cf             	mov    rdi,r9
   24c26:	ff 15 5c 38 03 00    	call   QWORD PTR [rip+0x3385c]        # 58488 <_DYNAMIC+0x240>
   24c2c:	48 8d 3d d5 25 03 00 	lea    rdi,[rip+0x325d5]        # 57208 <anon.5e37b2a355f3f40f4a08b3a945a506d5.149.llvm.4687050193203398573+0xa48>
   24c33:	ff 15 ef 39 03 00    	call   QWORD PTR [rip+0x339ef]        # 58628 <_DYNAMIC+0x3e0>
   24c39:	48 8d 15 88 26 03 00 	lea    rdx,[rip+0x32688]        # 572c8 <anon.5e37b2a355f3f40f4a08b3a945a506d5.149.llvm.4687050193203398573+0xb08>
   24c40:	48 89 c7             	mov    rdi,rax
   24c43:	ff 15 3f 38 03 00    	call   QWORD PTR [rip+0x3383f]        # 58488 <_DYNAMIC+0x240>
   24c49:	48 8d 15 d8 26 03 00 	lea    rdx,[rip+0x326d8]        # 57328 <anon.5e37b2a355f3f40f4a08b3a945a506d5.149.llvm.4687050193203398573+0xb68>
   24c50:	48 89 c7             	mov    rdi,rax
   24c53:	ff 15 2f 38 03 00    	call   QWORD PTR [rip+0x3382f]        # 58488 <_DYNAMIC+0x240>
   24c59:	48 8d 15 98 26 03 00 	lea    rdx,[rip+0x32698]        # 572f8 <anon.5e37b2a355f3f40f4a08b3a945a506d5.149.llvm.4687050193203398573+0xb38>
   24c60:	4c 89 c7             	mov    rdi,r8
   24c63:	ff 15 1f 38 03 00    	call   QWORD PTR [rip+0x3381f]        # 58488 <_DYNAMIC+0x240>
   24c69:	31 ff                	xor    edi,edi
   24c6b:	48 8d 15 a6 24 03 00 	lea    rdx,[rip+0x324a6]        # 57118 <anon.5e37b2a355f3f40f4a08b3a945a506d5.149.llvm.4687050193203398573+0x958>
   24c72:	48 89 ce             	mov    rsi,rcx
   24c75:	ff 15 0d 38 03 00    	call   QWORD PTR [rip+0x3380d]        # 58488 <_DYNAMIC+0x240>
   24c7b:	48 8d 15 be 26 03 00 	lea    rdx,[rip+0x326be]        # 57340 <anon.5e37b2a355f3f40f4a08b3a945a506d5.149.llvm.4687050193203398573+0xb80>
   24c82:	ff 15 00 38 03 00    	call   QWORD PTR [rip+0x33800]        # 58488 <_DYNAMIC+0x240>
   24c88:	cc                   	int3
   24c89:	cc                   	int3
   24c8a:	cc                   	int3
   24c8b:	cc                   	int3
   24c8c:	cc                   	int3
   24c8d:	cc                   	int3
   24c8e:	cc                   	int3
   24c8f:	cc                   	int3

0000000000024c90 <_ZN6single8v4_super15run_conditional17hc750c313dd432731E>:
   24c90:	41 57                	push   r15
   24c92:	41 56                	push   r14
   24c94:	41 54                	push   r12
   24c96:	53                   	push   rbx
   24c97:	48 83 ec 38          	sub    rsp,0x38
   24c9b:	49 89 fe             	mov    r14,rdi
   24c9e:	bf 50 00 00 00       	mov    edi,0x50
   24ca3:	ff 15 87 37 03 00    	call   QWORD PTR [rip+0x33787]        # 58430 <malloc@GLIBC_2.2.5>
   24ca9:	48 85 c0             	test   rax,rax
   24cac:	0f 84 aa 00 00 00    	je     24d5c <_ZN6single8v4_super15run_conditional17hc750c313dd432731E+0xcc>
   24cb2:	48 89 c3             	mov    rbx,rax
   24cb5:	66 c7 00 00 00       	mov    WORD PTR [rax],0x0
   24cba:	48 c7 40 08 00 00 00 	mov    QWORD PTR [rax+0x8],0x0
   24cc1:	00 
   24cc2:	66 c7 40 10 00 01    	mov    WORD PTR [rax+0x10],0x100
   24cc8:	48 c7 40 18 00 00 00 	mov    QWORD PTR [rax+0x18],0x0
   24ccf:	00 
   24cd0:	66 c7 40 20 00 02    	mov    WORD PTR [rax+0x20],0x200
   24cd6:	4c 89 70 28          	mov    QWORD PTR [rax+0x28],r14
   24cda:	c7 40 30 02 00 01 02 	mov    DWORD PTR [rax+0x30],0x2010002
   24ce1:	66 c7 40 40 03 00    	mov    WORD PTR [rax+0x40],0x3
   24ce7:	bf 40 00 00 00       	mov    edi,0x40
   24cec:	be 01 00 00 00       	mov    esi,0x1
   24cf1:	ff 15 61 37 03 00    	call   QWORD PTR [rip+0x33761]        # 58458 <calloc@GLIBC_2.2.5>
   24cf7:	48 85 c0             	test   rax,rax
   24cfa:	74 70                	je     24d6c <_ZN6single8v4_super15run_conditional17hc750c313dd432731E+0xdc>
   24cfc:	49 89 c6             	mov    r14,rax
   24cff:	48 c7 44 24 08 08 00 	mov    QWORD PTR [rsp+0x8],0x8
   24d06:	00 00 
   24d08:	48 89 44 24 10       	mov    QWORD PTR [rsp+0x10],rax
   24d0d:	48 c7 44 24 18 08 00 	mov    QWORD PTR [rsp+0x18],0x8
   24d14:	00 00 
   24d16:	48 c7 44 24 20 05 00 	mov    QWORD PTR [rsp+0x20],0x5
   24d1d:	00 00 
   24d1f:	48 89 5c 24 28       	mov    QWORD PTR [rsp+0x28],rbx
   24d24:	48 c7 44 24 30 05 00 	mov    QWORD PTR [rsp+0x30],0x5
   24d2b:	00 00 
   24d2d:	48 8d 7c 24 08       	lea    rdi,[rsp+0x8]
   24d32:	e8 79 00 00 00       	call   24db0 <_ZN6single8v4_super2Vm3run17h53d977c907806a80E>
   24d37:	49 89 c7             	mov    r15,rax
   24d3a:	4c 8b 25 ff 36 03 00 	mov    r12,QWORD PTR [rip+0x336ff]        # 58440 <free@GLIBC_2.2.5>
   24d41:	4c 89 f7             	mov    rdi,r14
   24d44:	41 ff d4             	call   r12
   24d47:	48 89 df             	mov    rdi,rbx
   24d4a:	41 ff d4             	call   r12
   24d4d:	4c 89 f8             	mov    rax,r15
   24d50:	48 83 c4 38          	add    rsp,0x38
   24d54:	5b                   	pop    rbx
   24d55:	41 5c                	pop    r12
   24d57:	41 5e                	pop    r14
   24d59:	41 5f                	pop    r15
   24d5b:	c3                   	ret
   24d5c:	bf 08 00 00 00       	mov    edi,0x8
   24d61:	be 50 00 00 00       	mov    esi,0x50
   24d66:	ff 15 54 37 03 00    	call   QWORD PTR [rip+0x33754]        # 584c0 <_DYNAMIC+0x278>
   24d6c:	bf 08 00 00 00       	mov    edi,0x8
   24d71:	be 40 00 00 00       	mov    esi,0x40
   24d76:	ff 15 fc 36 03 00    	call   QWORD PTR [rip+0x336fc]        # 58478 <_DYNAMIC+0x230>
   24d7c:	0f 0b                	ud2
   24d7e:	49 89 c6             	mov    r14,rax
   24d81:	48 8d 7c 24 08       	lea    rdi,[rsp+0x8]
   24d86:	e8 d5 d4 ff ff       	call   22260 <_ZN4core3ptr41drop_in_place$LT$single..baseline..Vm$GT$17h6ed74725b770ae07E>
   24d8b:	4c 89 f7             	mov    rdi,r14
   24d8e:	e8 5d fe 02 00       	call   54bf0 <_Unwind_Resume@plt>
   24d93:	49 89 c6             	mov    r14,rax
   24d96:	48 89 df             	mov    rdi,rbx
   24d99:	ff 15 a1 36 03 00    	call   QWORD PTR [rip+0x336a1]        # 58440 <free@GLIBC_2.2.5>
   24d9f:	4c 89 f7             	mov    rdi,r14
   24da2:	e8 49 fe 02 00       	call   54bf0 <_Unwind_Resume@plt>
   24da7:	cc                   	int3
   24da8:	cc                   	int3
   24da9:	cc                   	int3
   24daa:	cc                   	int3
   24dab:	cc                   	int3
   24dac:	cc                   	int3
   24dad:	cc                   	int3
   24dae:	cc                   	int3
   24daf:	cc                   	int3

0000000000024db0 <_ZN6single8v4_super2Vm3run17h53d977c907806a80E>:
   24db0:	41 57                	push   r15
   24db2:	41 56                	push   r14
   24db4:	41 54                	push   r12
   24db6:	53                   	push   rbx
   24db7:	50                   	push   rax
   24db8:	48 89 f8             	mov    rax,rdi
   24dbb:	48 8b 7f 28          	mov    rdi,QWORD PTR [rdi+0x28]
   24dbf:	48 85 ff             	test   rdi,rdi
   24dc2:	0f 84 25 02 00 00    	je     24fed <_ZN6single8v4_super2Vm3run17h53d977c907806a80E+0x23d>
   24dc8:	4c 8b 48 20          	mov    r9,QWORD PTR [rax+0x20]
   24dcc:	48 8b 50 08          	mov    rdx,QWORD PTR [rax+0x8]
   24dd0:	48 8b 70 10          	mov    rsi,QWORD PTR [rax+0x10]
   24dd4:	45 31 d2             	xor    r10d,r10d
   24dd7:	4c 8d 1d 9e 33 fe ff 	lea    r11,[rip+0xfffffffffffe339e]        # 817c <anon.5e37b2a355f3f40f4a08b3a945a506d5.148.llvm.4687050193203398573+0x28a>
   24dde:	66 0f 6f 05 aa 1b fe 	movdqa xmm0,XMMWORD PTR [rip+0xfffffffffffe1baa]        # 6990 <anon.58baeeae7d5fe476157d296c9f08f803.346.llvm.5844774155465566772+0x70>
   24de5:	ff 
   24de6:	66 0f 6f 0d 82 1b fe 	movdqa xmm1,XMMWORD PTR [rip+0xfffffffffffe1b82]        # 6970 <anon.58baeeae7d5fe476157d296c9f08f803.346.llvm.5844774155465566772+0x50>
   24ded:	ff 
   24dee:	66 0f 6f 15 fa 1c fe 	movdqa xmm2,XMMWORD PTR [rip+0xfffffffffffe1cfa]        # 6af0 <anon.58baeeae7d5fe476157d296c9f08f803.1.llvm.5844774155465566772+0x10>
   24df5:	ff 
   24df6:	66 0f ef db          	pxor   xmm3,xmm3
   24dfa:	66 0f 76 e4          	pcmpeqd xmm4,xmm4
   24dfe:	66 0f 6f 2d ba 1c fe 	movdqa xmm5,XMMWORD PTR [rip+0xfffffffffffe1cba]        # 6ac0 <anon.58baeeae7d5fe476157d296c9f08f803.346.llvm.5844774155465566772+0x1a0>
   24e05:	ff 
   24e06:	eb 17                	jmp    24e1f <_ZN6single8v4_super2Vm3run17h53d977c907806a80E+0x6f>
   24e08:	49 89 d8             	mov    r8,rbx
   24e0b:	4c                   	rex.WR
   24e0c:	89                   	.byte 0x89
