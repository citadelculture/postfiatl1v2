use postfiat_state_engine::{bare_root,wrap,Block,Config,Engine,Limits,Origin,View};
use postfiat_types::{Account,LedgerState,keyed_ledger::{entries,decode,Mirror,Rows}};
use std::{io,sync::{Arc,Mutex}};
#[path="source/crates/node/src/keyed_ledger.rs"]
mod reviewed_node_helper;

fn configuration(l:&LedgerState)->Config {
    Config::new(Origin{chain_id:b"review559".to_vec(),genesis_digest:[1;48],version:1,parent_id:[2;48],
        wrapped_root:wrap(b"review559",&[1;48],1,&bare_root(entries(l).unwrap()).unwrap()).unwrap()},
        Limits{record:1<<20,stage:8<<20,resident:128<<20,leases:8,disk_reserve:0},&[3;32]).unwrap()
}
fn read_rows(v:&View)->Rows {
    let mut rows=Rows::new();v.visit(|k,v|{rows.insert(k.to_vec(),v.to_vec());Ok(())}).unwrap();rows
}
// Independent replay oracle reconstructs a full row diff from saved synthetic
// final ledger states. This is not the author's archive callback or live execution.
fn replay(parent:&View,evidence:&[u8])->io::Result<Block>{
    let ledger:LedgerState=serde_json::from_slice(evidence)?;let full=entries(&ledger)?;
    let before=read_rows(parent);let mut delta=postfiat_types::keyed_ledger::Changes::new();
    for k in before.keys().chain(full.keys()) {
        if before.get(k)!=full.get(k){delta.insert(k.clone(),full.get(k).cloned());}
    }
    Ok(Block{height:parent.height()+1,parent:parent.id(),id:[(parent.height()+1)as u8;48],
        version:parent.version(),prior:parent.checkpoint(),due:false,signed_root:None,receipts:vec![],
        changes:reviewed_node_helper::engine_changes(delta)})
}
#[test]
fn original_journal_commits_equal_full_oracle_and_durable_reopen_replay(){
    let mut l=LedgerState::new((0..6).map(|i|Account::new(format!("account{i}"),i,None)).collect());
    let config=configuration(&l);let mut mirror=Mirror::new(&mut l).unwrap();
    let pending:Arc<Mutex<Option<Block>>>=Arc::default();let receive=pending.clone();
    let temp=tempfile::tempdir().unwrap();let dir=temp.path().join("rows");
    let mut engine=Engine::create(&dir,config.clone(),mirror.rows().clone().into_iter(),move|_,e|{
        let b=receive.lock().unwrap().take().ok_or_else(||io::Error::other("missing synthetic block"))?;
        let _:LedgerState=serde_json::from_slice(e)?;Ok(b)
    },None).unwrap();
    for height in 1..=16u64 {
        match height%4{
            0=>{l.accounts.remove(0);},
            1=>l.accounts.push(Account::new(format!("new{height}"),height,None)),
            2=>l.accounts.reverse(),
            _=>{l.accounts[0].balance+=height;},
        }
        if height%3==0{l.collected_private_fees.clear();}else{l.collected_private_fees.insert("é".into(),height);}
        l.fastswap_activation_height=Some(height);
        let parent=engine.view().unwrap();
        let delta=mirror.advance(&mut l).unwrap();let id=[height as u8;48];
        *pending.lock().unwrap()=Some(Block{height,parent:parent.id(),id,version:parent.version(),
            prior:parent.checkpoint(),due:false,signed_root:None,receipts:vec![],changes:reviewed_node_helper::engine_changes(delta)});
        drop(parent);engine.submit(height,id,&serde_json::to_vec(&l).unwrap()).unwrap();
        let v=engine.view().unwrap();let full=entries(&l).unwrap();
        assert_eq!(read_rows(&v),full);assert_eq!(v.rows(),full.len()as u64);
        assert_eq!(v.root(),reviewed_node_helper::full_root(&l).unwrap());
    }
    drop(engine);
    let reopened=Engine::open(&dir,config,replay,None).unwrap();let v=reopened.view().unwrap();
    assert_eq!(v.height(),16);assert_eq!(read_rows(&v),entries(&l).unwrap());
    assert_eq!(decode(&read_rows(&v)).unwrap(),l);
    println!("16 synthetic journal commits and durable reopen replay matched full rows and SBK1 roots");
}

#[test]
fn negative_control_wrong_expected_genesis_root_is_rejected(){
    let l=LedgerState::new(vec![Account::new("present",1,None)]);
    let wrong=configuration(&LedgerState::empty());let temp=tempfile::tempdir().unwrap();
    assert!(Engine::create(&temp.path().join("rows"),wrong,entries(&l).unwrap().into_iter(),replay,None).is_err());
}
