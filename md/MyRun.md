技術架構】 
語言: rust

--------------------------------------------------
【可以修改清單】 


-------------------------------------------------
【功能需求】 

┌── OpenResendE0A1Schedule
│   ├── package com.fubonlife.amlr.batch.schedule
│   ├── Annotation：@Slf4j
│   ├── resendEFileMain
│   │   ├── 目標執行時間：每天 02:00 AM 台北時間
│   │   └── 呼叫 OpenResendE0A1Service.resendEFileMain()
│   └── resendEFileRelaction
│       ├── 執行時間：每天 02:00 AM 台北時間
│       └── 呼叫 OpenResendE0A1Service.resendEFileRelaction()